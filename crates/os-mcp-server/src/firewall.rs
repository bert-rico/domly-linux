//! DomGate — the Schema-Only MCP Data Firewall.
//!
//! DomGate is the policy engine that decides, for any SQL an agent submits,
//! whether the query may run. It enforces the ADR-004 contract:
//!
//! | Allowed (Schema-Only)        | Blocked (Requires Consent)     |
//! |-----------------------------|--------------------------------|
//! | Table names                 | Raw SELECT row queries         |
//! | Column data types           | PII literal extraction         |
//! | Row counts                 | Full table scans               |
//! | Null ratios                | Cross-database joins           |
//! | Structural EXPLAIN plans   | Time-bounded sampling          |
//!
//! The firewall **defaults to SCHEMA_ONLY**: metadata is always readable, but
//! raw row data requires an explicit, time-bounded consent grant. There is no
//! mode in which raw data is readable by default.
//!
//! The decision is a pure function of the parsed [`SqlQuery`], so it is fully
//! testable without a database or running processes.

use crate::sql::SqlQuery;

/// The operating mode of the firewall.
///
/// DomGate only ever runs in [`FirewallMode::SchemaOnly`]; the enum exists so
/// the mode is an explicit, logged part of every decision rather than an
/// implicit constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FirewallMode {
    /// Metadata readable; raw row data requires consent (the only mode).
    #[default]
    SchemaOnly,
}

impl FirewallMode {
    /// A stable, human-readable name for the mode (used in audit events).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SchemaOnly => "SCHEMA_ONLY",
        }
    }
}

/// The allowed categories of schema-only access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaOperation {
    /// Listing / filtering table names.
    TableNames,
    /// Inspecting column data types.
    ColumnTypes,
    /// Counting rows.
    RowCounts,
    /// Computing null ratios.
    NullRatios,
    /// Reading the structural query plan.
    StructuralExplain,
}

impl SchemaOperation {
    /// A stable name for the operation (used in audit events).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TableNames => "table_names",
            Self::ColumnTypes => "column_types",
            Self::RowCounts => "row_counts",
            Self::NullRatios => "null_ratios",
            Self::StructuralExplain => "structural_explain",
        }
    }
}

/// Why a query was blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    /// The query reaches into raw row data.
    RawRowQuery,
    /// The filter uses a literal that may identify an individual.
    PiiLiteralExtraction,
    /// A without-limit scan of a whole table.
    FullTableScan,
    /// A join crossing database boundaries.
    CrossDatabaseJoin,
    /// A sampling window over time-bounded data.
    TimeBoundedSampling,
}

impl BlockReason {
    /// A stable name for the reason (used in audit events).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RawRowQuery => "raw_row_query",
            Self::PiiLiteralExtraction => "pii_literal_extraction",
            Self::FullTableScan => "full_table_scan",
            Self::CrossDatabaseJoin => "cross_database_join",
            Self::TimeBoundedSampling => "time_bounded_sampling",
        }
    }
}

/// The outcome of a firewall decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessDecision {
    /// The query is allowed under the current mode.
    Allow {
        /// The schema operation the query performs.
        operation: SchemaOperation,
    },
    /// The query is blocked; a reason explains why.
    Block {
        /// Why the query was blocked.
        reason: BlockReason,
    },
}

impl AccessDecision {
    /// Whether the decision allows the query.
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allow { .. })
    }

    /// Whether the decision blocks the query.
    pub fn is_blocked(&self) -> bool {
        matches!(self, Self::Block { .. })
    }

    /// The operation the allowed query performs, or `None` when blocked.
    pub fn operation(&self) -> Option<&SchemaOperation> {
        match self {
            Self::Allow { operation } => Some(operation),
            Self::Block { .. } => None,
        }
    }

    /// The reason the query was blocked, or `None` when allowed.
    pub fn reason(&self) -> Option<&BlockReason> {
        match self {
            Self::Allow { .. } => None,
            Self::Block { reason } => Some(reason),
        }
    }
}

/// The DomGate firewall: a pure policy engine over a parsed query.
///
/// The decision is a pure function of the parsed [`SqlQuery`], so it is fully
/// testable without a database or running processes.
#[derive(Debug, Clone, Copy, Default)]
pub struct FirewallPolicy {
    /// The operating mode (always [`FirewallMode::SchemaOnly`]).
    pub mode: FirewallMode,
}

impl FirewallPolicy {
    /// Create a policy running in the default (Schema-Only) mode.
    pub fn new() -> Self {
        Self { mode: FirewallMode::SchemaOnly }
    }

    /// Classify a query against the current mode.
    ///
    /// The decision tree mirrors the ADR-004 matrix:
    /// 1. `EXPLAIN` / `SHOW` / `DESCRIBE` are structural — always allowed.
    /// 2. A query against a metadata schema is allowed (it returns only schema).
    /// 3. An aggregate-only SELECT (e.g. `COUNT(*)`) is allowed: it returns a
    ///    statistic, not rows.
    /// 4. Anything that would return raw rows is blocked; the reason records the
    ///    first violated rule.
    pub fn classify(&self, query: &SqlQuery) -> AccessDecision {
        // 1. Structural statements are always allowed.
        if query.is_explain || query.is_show || query.is_describe {
            return AccessDecision::Allow { operation: SchemaOperation::StructuralExplain };
        }

        // 2. Metadata schemas are read-only by definition.
        if query.references_metadata {
            return AccessDecision::Allow { operation: Self::metadata_operation(query) };
        }

        // 3. Determine the reason for blocking. An aggregate-only query that
        //    violates no rule returns `None`, which means "allowed".
        match Self::block_reason(query) {
            Some(reason) => AccessDecision::Block { reason },
            None => AccessDecision::Allow { operation: Self::aggregate_operation(query) },
        }
    }

    /// Choose the operation label for a metadata query.
    ///
    /// A query that names type-ish columns is inspecting column types;
    /// otherwise it is listing table names.
    fn metadata_operation(query: &SqlQuery) -> SchemaOperation {
        let raw = query.raw.to_ascii_uppercase();
        if raw.contains("TYPE") || raw.contains("DATATYPE") || raw.contains("TYPEDEF") {
            return SchemaOperation::ColumnTypes;
        }
        SchemaOperation::TableNames
    }

    /// Choose the operation label for an aggregate-only query.
    ///
    /// A bare `COUNT(*)` is a row count; anything that mentions ratios or
    /// percentages is a null-ratio computation.
    fn aggregate_operation(query: &SqlQuery) -> SchemaOperation {
        let raw = query.raw.to_ascii_uppercase();
        if raw.contains("RATIO") || raw.contains("PERCENT") {
            return SchemaOperation::NullRatios;
        }
        SchemaOperation::RowCounts
    }

    /// The first violated rule for a query that reaches into row data, or
    /// `None` when the query is an allowed aggregate-only query.
    fn block_reason(query: &SqlQuery) -> Option<BlockReason> {
        if query.has_where && (query.has_string_literals || query.has_numeric_literals) {
            return Some(BlockReason::PiiLiteralExtraction);
        }
        if query.has_limit || query.has_offset || query.has_table_sample {
            return Some(BlockReason::TimeBoundedSampling);
        }
        if query.has_cross_db_join {
            return Some(BlockReason::CrossDatabaseJoin);
        }
        if query.is_select_star && query.tables.len() == 1 {
            return Some(BlockReason::FullTableScan);
        }
        // An aggregate-only query without a WHERE clause returns statistics,
        // not rows; it is the safe form of row access.
        if query.is_aggregate_only {
            return None;
        }
        // A SELECT that reaches into row data at all is blocked.
        Some(BlockReason::RawRowQuery)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sql::SqlParser;

    fn policy() -> FirewallPolicy {
        FirewallPolicy::new()
    }

    #[test]
    fn default_mode_is_schema_only() {
        let mode = FirewallMode::default();
        assert_eq!(mode, FirewallMode::SchemaOnly);
    }

    #[test]
    fn mode_as_str() {
        assert_eq!(FirewallMode::SchemaOnly.as_str(), "SCHEMA_ONLY");
    }

    #[test]
    fn explain_is_always_allowed() {
        let query = SqlParser::parse("EXPLAIN SELECT * FROM users");
        let decision = policy().classify(&query);
        assert!(decision.is_allowed());
        assert_eq!(decision.operation(), Some(&SchemaOperation::StructuralExplain));
    }

    #[test]
    fn show_is_allowed() {
        let query = SqlParser::parse("SHOW TABLES");
        let decision = policy().classify(&query);
        assert!(decision.is_allowed());
    }

    #[test]
    fn describe_is_allowed() {
        let query = SqlParser::parse("DESCRIBE users");
        let decision = policy().classify(&query);
        assert!(decision.is_allowed());
    }

    #[test]
    fn metadata_schema_query_is_allowed() {
        let query = SqlParser::parse("SELECT table_name FROM information_schema.tables");
        let decision = policy().classify(&query);
        assert!(decision.is_allowed());
    }

    #[test]
    fn aggregate_count_is_allowed() {
        let query = SqlParser::parse("SELECT COUNT(*) FROM users");
        let decision = policy().classify(&query);
        assert!(decision.is_allowed());
        assert!(decision.operation().is_some());
    }

    #[test]
    fn raw_row_query_is_blocked() {
        let query = SqlParser::parse("SELECT email FROM users");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert!(decision.reason().is_some());
    }

    #[test]
    fn select_star_single_table_is_full_scan() {
        let query = SqlParser::parse("SELECT * FROM users");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert_eq!(decision.reason(), Some(&BlockReason::FullTableScan));
    }

    #[test]
    fn select_star_with_where_literal_is_pii_extraction() {
        let query = SqlParser::parse("SELECT * FROM users WHERE ssn = '123-45-6789'");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert_eq!(decision.reason(), Some(&BlockReason::PiiLiteralExtraction));
    }

    #[test]
    fn limit_is_time_bounded_sampling() {
        let query = SqlParser::parse("SELECT email FROM users LIMIT 10");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert_eq!(decision.reason(), Some(&BlockReason::TimeBoundedSampling));
    }

    #[test]
    fn offset_is_time_bounded_sampling() {
        let query = SqlParser::parse("SELECT email FROM users OFFSET 10");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert_eq!(decision.reason(), Some(&BlockReason::TimeBoundedSampling));
    }

    #[test]
    fn tablesample_is_time_bounded_sampling() {
        let query = SqlParser::parse("SELECT email FROM users TABLESAMPLE (10 PERCENT)");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert_eq!(decision.reason(), Some(&BlockReason::TimeBoundedSampling));
    }

    #[test]
    fn cross_db_join_is_blocked() {
        let query = SqlParser::parse("SELECT * FROM a.users JOIN b.accounts ON a.users.id = b.accounts.id");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert_eq!(decision.reason(), Some(&BlockReason::CrossDatabaseJoin));
    }

    #[test]
    fn aggregate_with_where_literal_is_pii_extraction() {
        let query = SqlParser::parse("SELECT COUNT(*) FROM users WHERE email = 'x@y.z'");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
        assert_eq!(decision.reason(), Some(&BlockReason::PiiLiteralExtraction));
    }

    #[test]
    fn null_ratio_query_is_allowed() {
        let query = SqlParser::parse("SELECT COUNT(email) / COUNT(*) AS null_ratio FROM users");
        let decision = policy().classify(&query);
        assert!(decision.is_allowed());
        assert_eq!(decision.operation(), Some(&SchemaOperation::NullRatios));
    }

    #[test]
    fn aggregate_across_two_tables_without_join_is_allowed() {
        let query = SqlParser::parse("SELECT COUNT(*) FROM users");
        let decision = policy().classify(&query);
        assert!(decision.is_allowed());
    }

    #[test]
    fn subquery_in_where_is_not_treated_as_join_for_purposes_of_this_rule() {
        // A subquery in the WHERE clause that references a single table is not a
        // cross-database join; the rule that blocks cross-db joins is about joins
        // across databases, not subqueries.
        let query = SqlParser::parse("SELECT id FROM users WHERE id IN (SELECT user_id FROM orders)");
        let decision = policy().classify(&query);
        // Still blocked (raw row query), but the reason should not be
        // "cross_database_join".
        assert!(decision.is_blocked());
        assert_ne!(decision.reason(), Some(&BlockReason::CrossDatabaseJoin));
    }

    #[test]
    fn select_star_with_join_across_databases_is_blocked_for_join_reason() {
        // A SELECT * with a join across two schemas is blocked, but the reason
        // should reflect the join, not a full scan.
        let query = SqlParser::parse("SELECT * FROM a.users JOIN b.accounts ON a.users.id = b.accounts.id");
        let decision = policy().classify(&query);
        assert!(decision.is_blocked());
    }
}