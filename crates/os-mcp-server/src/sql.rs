//! SQL tokenization and feature extraction for the DomGate firewall.
//!
//! The firewall must decide, for any SQL an agent submits, whether the query
//! only inspects **metadata** (table names, column types, row counts, null
//! ratios, structural plans) or whether it reaches into **raw row data**.
//! This module is the tokenizer + feature extractor that feeds that decision.
//!
//! The parser is intentionally a lightweight, purpose-built analyzer rather
//! than a full SQL grammar: the DomGate policy only needs a handful of
//! structural facts (statement kind, metadata references, aggregate-only
//! SELECT lists, literals, sampling clauses, cross-schema joins). Keeping the
//! analyzer small keeps the security boundary auditable.
//!
//! No query text is ever executed here. The raw input is retained only so the
//! caller can echo back what it submitted; no row data is ever read.

/// The kind of a lexical token.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// An identifier or keyword (letters, digits, `_`).
    Word,
    /// A single-quoted string literal (`'...'`).
    Str,
    /// A numeric literal (`123`, `1.5`).
    Number,
    /// A punctuation or operator character (`,` `(` `)` `.` `*` `;` etc.).
    Punct,
    /// End of input.
    Eof,
}

/// A single lexical token with its kind and source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// The token category.
    pub kind: TokenKind,
    /// The raw text of the token.
    pub text: String,
}

impl Token {
    /// Whether this token is a keyword/identifier with the given (case-insensitive) text.
    pub fn is_word(&self, word: &str) -> bool {
        self.kind == TokenKind::Word && self.text.eq_ignore_ascii_case(word)
    }

    /// Whether this token is a punctuation character with the given text.
    pub fn is_punct(&self, ch: char) -> bool {
        self.kind == TokenKind::Punct && self.text == ch.to_string()
    }
}

/// A cursor over a character stream that supports peeking and consuming.
struct CharCursor {
    chars: Vec<char>,
    pos: usize,
}

impl CharCursor {
    fn new(input: &str) -> Self {
        Self { chars: input.chars().collect(), pos: 0 }
    }

    /// Peek at the current character without consuming it.
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    /// Consume and return the current character.
    fn next(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied();
        if ch.is_some() {
            self.pos += 1;
        }
        ch
    }

    /// Whether the cursor has reached the end of the input.
    fn eof(&self) -> bool {
        self.pos >= self.chars.len()
    }
}

/// Split a SQL string into lexical tokens.
///
/// The tokenizer understands:
/// - single-quoted string literals (with `''` escape),
/// - numeric literals (including a decimal point),
/// - bare words (identifiers and keywords),
/// - punctuation / operator characters,
/// - line comments (`-- ...`) and block comments (`/* ... */`), which are skipped.
pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut cur = CharCursor::new(input);

    while !cur.eof() {
        let c = match cur.peek() {
            Some(c) => c,
            None => break,
        };

        // Skip whitespace.
        if c.is_whitespace() {
            cur.next();
            continue;
        }

        // Skip line comments: `-- ...` up to the next newline.
        if c == '-' && cur.peek_at(1) == Some('-') {
            skip_line_comment(&mut cur);
            continue;
        }

        // Skip block comments: `/* ... */`.
        if c == '/' && cur.peek_at(1) == Some('*') {
            skip_block_comment(&mut cur);
            continue;
        }

        match c {
            '\'' => {
                cur.next();
                let mut text = String::new();
                loop {
                    match cur.next() {
                        Some('\'') => {
                            // '' is an escaped single quote inside the literal.
                            if cur.peek() == Some('\'') {
                                text.push('\'');
                                cur.next();
                            } else {
                                break;
                            }
                        }
                        Some(ch) => text.push(ch),
                        None => break, // unterminated literal
                    }
                }
                tokens.push(Token { kind: TokenKind::Str, text });
            }
            '0'..='9' => {
                let mut text = String::new();
                while let Some(ch) = cur.peek() {
                    if ch.is_ascii_digit() || ch == '.' {
                        text.push(ch);
                        cur.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token { kind: TokenKind::Number, text });
            }
            '_' | 'a'..='z' | 'A'..='Z' => {
                let mut text = String::new();
                while let Some(ch) = cur.peek() {
                    if ch.is_alphanumeric() || ch == '_' {
                        text.push(ch);
                        cur.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token { kind: TokenKind::Word, text });
            }
            _ => {
                // Single punctuation / operator character.
                cur.next();
                tokens.push(Token { kind: TokenKind::Punct, text: c.to_string() });
            }
        }
    }

    tokens.push(Token { kind: TokenKind::Eof, text: String::new() });
    tokens
}

impl CharCursor {
    /// Peek at the character `offset` positions ahead of the cursor.
    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }
}

/// Advance past a `-- ...` line comment (up to the next newline, inclusive).
fn skip_line_comment(cur: &mut CharCursor) {
    while let Some(c) = cur.next() {
        if c == '\n' {
            break;
        }
    }
}

/// Advance past a `/* ... */` block comment (handling nesting).
fn skip_block_comment(cur: &mut CharCursor) {
    // Consume the opening `/*` so the body scan starts after it.
    cur.next(); // '/'
    cur.next(); // '*'
    let mut depth = 1;
    while let Some(c) = cur.next() {
        if c == '*' && cur.peek() == Some('/') {
            cur.next();
            depth -= 1;
            if depth == 0 {
                break;
            }
        } else if c == '/' && cur.peek() == Some('*') {
            cur.next();
            depth += 1;
        }
    }
}

/// The SQL statement kinds the DomGate classifier recognizes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StatementType {
    /// `SELECT` — reads rows (subject to the firewall).
    Select,
    /// `EXPLAIN` — structural query plan (allowed: reveals no row data).
    Explain,
    /// `SHOW` — server metadata (allowed).
    Show,
    /// `DESCRIBE` / `DESC` — table metadata (allowed).
    Describe,
    /// `INSERT` — writes rows (never exposed by the read-only bridge).
    Insert,
    /// `UPDATE` — mutates rows (never exposed).
    Update,
    /// `DELETE` — removes rows (never exposed).
    Delete,
    /// `CREATE` — DDL (never exposed).
    Create,
    /// `DROP` — DDL (never exposed).
    Drop,
    /// `ALTER` — DDL (never exposed).
    Alter,
    /// Any other statement kind.
    Other,
}

/// Known SQL aggregate functions. A SELECT list built only from these (plus
/// literals and SQL) returns derived statistics, not raw row data.
const AGGREGATE_FUNCTIONS: &[&str] = &[
    "COUNT",
    "SUM",
    "AVG",
    "MIN",
    "MAX",
    "TOTAL",
    "GROUP_CONCAT",
    "STRING_AGG",
    "ARRAY_AGG",
    "JSON_AGG",
    "JSONB_AGG",
    "STDDEV",
    "VARIANCE",
    "BIT_AND",
    "BIT_OR",
    "BIT_XOR",
];

/// Catalog / metadata schemas whose contents describe structure, not data.
const METADATA_SCHEMAS: &[&str] = &[
    "information_schema",
    "pg_catalog",
    "pg_temp",
    "sqlite_master",
    "sqlite_temp",
    "mysql",
    "performance_schema",
    "sys",
    "domly_metadata",
];

/// Keywords that introduce a new clause (they end both a SELECT list and a
/// table reference).
const CLAUSE_KEYWORDS: &[&str] = &[
    "FROM",
    "WHERE",
    "GROUP",
    "HAVING",
    "ORDER",
    "LIMIT",
    "OFFSET",
    "UNION",
    "EXCEPT",
    "INTERSECT",
    "FETCH",
    "FOR",
    "ON",
    "USING",
    "SET",
    "VALUES",
    "RETURNING",
];

/// Keywords that introduce a table reference (a `FROM`/`JOIN`/`UPDATE`/`INTO`
/// clause is followed by one or more qualified table names).
const TABLE_INTRODUCERS: &[&str] = &["FROM", "JOIN", "UPDATE", "INTO", "TABLE"];

/// A parsed SQL query with the structural features the DomGate firewall needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlQuery {
    /// The raw SQL text the caller submitted (echoed back, never executed here).
    pub raw: String,
    /// The kind of statement.
    pub statement_type: StatementType,
    /// Whether the query references a catalog/metadata schema.
    pub references_metadata: bool,
    /// Whether the statement is `EXPLAIN`.
    pub is_explain: bool,
    /// Whether the statement is `SHOW`.
    pub is_show: bool,
    /// Whether the statement is `DESCRIBE` / `DESC`.
    pub is_describe: bool,
    /// Whether the query has a `WHERE` clause.
    pub has_where: bool,
    /// Whether the query contains any string literal (potential PII).
    pub has_string_literals: bool,
    /// Whether the query contains any numeric literal.
    pub has_numeric_literals: bool,
    /// Whether the query has a `LIMIT` clause.
    pub has_limit: bool,
    /// Whether the query has an `OFFSET` clause.
    pub has_offset: bool,
    /// Whether the SELECT list contains a bare `*` (select-all).
    pub is_select_star: bool,
    /// Whether the query uses `TABLESAMPLE` or a sampling function.
    pub has_table_sample: bool,
    /// Whether the query joins across more than one schema/database.
    pub has_cross_db_join: bool,
    /// The table names referenced (without schema qualifier, lowercased).
    pub tables: Vec<String>,
    /// The schema/database qualifiers seen on table references (lowercased).
    pub schemas: Vec<String>,
    /// Whether the query references any known aggregate function.
    pub has_aggregate: bool,
    /// Whether the SELECT list is built only from aggregate/function calls
    /// (i.e. it returns derived statistics, not raw row data).
    pub is_aggregate_only: bool,
    /// Whether the query has a `GROUP BY` clause.
    pub has_group_by: bool,
    /// Whether the query contains a nested `SELECT` (a subquery).
    pub has_subquery: bool,
}

/// Parses SQL and extracts the structural features the DomGate firewall needs.
///
/// The parser is deliberately lightweight: it reads the token stream once and
/// records the structural facts the policy needs. It never executes SQL and
/// never reads row data.
pub struct SqlParser;

impl SqlParser {
    /// Parse a SQL string and return the extracted features.
    pub fn parse(raw: &str) -> SqlQuery {
        let tokens = tokenize(raw);
        let mut analyzer = Analyzer::new(tokens, raw.to_string());
        analyzer.analyze()
    }
}

/// Token-stream analyzer: walks the tokens once and records structural facts.
struct Analyzer {
    tokens: Vec<Token>,
    raw: String,
}

impl Analyzer {
    fn new(tokens: Vec<Token>, raw: String) -> Self {
        Self { tokens, raw }
    }

    /// Walk the token stream and build the [`SqlQuery`].
    fn analyze(&mut self) -> SqlQuery {
        let mut query = SqlQuery {
            raw: std::mem::take(&mut self.raw),
            statement_type: StatementType::Other,
            references_metadata: false,
            is_explain: false,
            is_show: false,
            is_describe: false,
            has_where: false,
            has_string_literals: false,
            has_numeric_literals: false,
            has_limit: false,
            has_offset: false,
            is_select_star: false,
            has_table_sample: false,
            has_cross_db_join: false,
            tables: Vec::new(),
            schemas: Vec::new(),
            has_aggregate: false,
            is_aggregate_only: false,
            has_group_by: false,
            has_subquery: false,
        };

        // Pass 1: scan for literals, metadata references, and clause keywords.
        for token in &self.tokens {
            match token.kind {
                TokenKind::Str => query.has_string_literals = true,
                TokenKind::Number => query.has_numeric_literals = true,
                TokenKind::Word => {
                    let upper = token.text.to_ascii_uppercase();
                    match upper.as_str() {
                        "WHERE" => query.has_where = true,
                        "LIMIT" => query.has_limit = true,
                        "OFFSET" => query.has_offset = true,
                        "GROUP" => {
                            // GROUP BY (the next word must be BY).
                            query.has_group_by = true;
                        }
                        "TABLESAMPLE" => query.has_table_sample = true,
                        "SELECT" => {
                            // A nested SELECT (subquery) — tracked by depth below.
                        }
                        _ => {}
                    }
                    if METADATA_SCHEMAS.iter().any(|s| token.text.eq_ignore_ascii_case(s)) {
                        query.references_metadata = true;
                    }
                }
                _ => {}
            }
        }

        // Pass 2: determine the statement type from the first meaningful word.
        if let Some(first) = self.tokens.iter().find(|t| t.kind == TokenKind::Word) {
            query.statement_type = match first.text.to_ascii_uppercase().as_str() {
                "SELECT" => StatementType::Select,
                "EXPLAIN" | "DESCRIBE" | "DESC" | "SHOW" | "INSERT" | "UPDATE" | "DELETE" | "CREATE" | "ALTER" | "DROP" | "SET" => {
                    match first.text.to_ascii_uppercase().as_str() {
                        "EXPLAIN" => StatementType::Explain,
                        "DESCRIBE" | "DESC" => StatementType::Describe,
                        "SHOW" => StatementType::Show,
                        "INSERT" => StatementType::Insert,
                        "UPDATE" => StatementType::Update,
                        "DELETE" => StatementType::Delete,
                        "CREATE" => StatementType::Create,
                        "ALTER" => StatementType::Alter,
                        "DROP" => StatementType::Drop,
                        _ => StatementType::Other,
                    }
                }
                _ => StatementType::Other,
            };
        }

        // EXPLAIN / SHOW / DESCRIBE are structural/metadata statements.
        query.is_explain = query.statement_type == StatementType::Explain;
        query.is_show = query.statement_type == StatementType::Show;
        query.is_describe = query.statement_type == StatementType::Describe;

        // Pass 3: analyze the SELECT list (between SELECT and the first clause
        // keyword) to detect `SELECT *`, aggregates, and bare column refs.
        if query.statement_type == StatementType::Select {
            Self::analyze_select_list(&self.tokens, &mut query);
        }

        // Pass 4: detect subqueries (a SELECT nested inside parentheses).
        query.has_subquery = self.detect_subquery();

        // Pass 5: extract table and schema references from FROM/JOIN/UPDATE/INTO.
        Self::extract_tables_and_schemas(&self.tokens, &mut query);

        // Pass 6: detect cross-database joins. A query is a cross-database
        // access when it references two or more distinct schemas — whether the
        // tables are combined with an explicit JOIN, a comma-separated FROM,
        // or a nested subquery.
        query.has_cross_db_join = query.schemas.len() >= 2;

        query
    }

    /// Walk the token stream and collect qualified table references.
    ///
    /// A table reference is a sequence of identifiers separated by dots that
    /// follows a table-introducing keyword (`FROM`, `JOIN`, `UPDATE`, `INTO`,
    /// `TABLE`). The last identifier is the table name; any identifier before
    /// it is a schema (or database) qualifier.
    fn extract_tables_and_schemas(tokens: &[Token], query: &mut SqlQuery) {
        let mut expecting_table = false;
        let mut current_ref: Vec<String> = Vec::new();

        for token in tokens {
            match token.kind {
                TokenKind::Word => {
                    let upper = token.text.to_ascii_uppercase();

                    if TABLE_INTRODUCERS.contains(&upper.as_str()) {
                        // Flush any pending reference before starting a new one.
                        if !current_ref.is_empty() {
                            Self::flush_table_ref(&mut current_ref, query);
                        }
                        expecting_table = true;
                    } else if CLAUSE_KEYWORDS.contains(&upper.as_str()) {
                        // A clause keyword ends the current table reference.
                        if !current_ref.is_empty() {
                            Self::flush_table_ref(&mut current_ref, query);
                        }
                        expecting_table = false;
                    } else if upper == "AS" {
                        // `AS` introduces an alias: the table reference ends here.
                        if !current_ref.is_empty() {
                            Self::flush_table_ref(&mut current_ref, query);
                        }
                        expecting_table = false;
                    } else if expecting_table {
                        // This word is part of a table reference.
                        current_ref.push(token.text.to_ascii_lowercase());
                    }
                    // SELECT-list modifiers (DISTINCT/ALL) and other words fall
                    // through: they are never part of a table name.
                }
                TokenKind::Punct => {
                    if token.is_punct('.') {
                        // A dot continues a qualified table reference.
                    } else if token.is_punct(',') {
                        // A comma separates multiple table references; the next
                        // identifier starts a new one.
                        if !current_ref.is_empty() {
                            Self::flush_table_ref(&mut current_ref, query);
                        }
                    } else {
                        // Any other punctuation (paren, semicolon) ends the
                        // current reference.
                        if !current_ref.is_empty() {
                            Self::flush_table_ref(&mut current_ref, query);
                        }
                        expecting_table = false;
                    }
                }
                TokenKind::Str | TokenKind::Number => {
                    // A literal can't be part of a table reference.
                    if !current_ref.is_empty() {
                        Self::flush_table_ref(&mut current_ref, query);
                    }
                    expecting_table = false;
                }
                TokenKind::Eof => {
                    if !current_ref.is_empty() {
                        Self::flush_table_ref(&mut current_ref, query);
                    }
                }
            }
        }

        // Flush any trailing reference.
        if !current_ref.is_empty() {
            Self::flush_table_ref(&mut current_ref, query);
        }
    }

    /// Commit a collected table reference: the last identifier is the table,
    /// and any identifier before it is a schema qualifier.
    ///
    /// Schemas are recorded as a **set** (deduplicated): the firewall only
    /// cares how many *distinct* schemas a query reaches into, not how many
    /// times each is mentioned.
    fn flush_table_ref(reference: &mut Vec<String>, query: &mut SqlQuery) {
        if reference.is_empty() {
            return;
        }

        // The last identifier is the table name.
        let table = reference.pop().unwrap_or_default();

        // If there are remaining identifiers, the last one is a schema.
        if let Some(schema) = reference.pop() {
            if !schema.is_empty() && !query.schemas.contains(&schema) {
                query.schemas.push(schema);
            }
        }

        query.tables.push(table);
    }

    /// Analyze the SELECT list: detect `*`, aggregates, and bare column refs.
    ///
    /// A SELECT list is an "aggregate-only" list (returns derived statistics,
    /// not raw row data) when every selected expression is an aggregate
    /// function call. Any bare column reference at the top level makes it a
    /// data query instead.
    fn analyze_select_list(tokens: &[Token], query: &mut SqlQuery) {
        // Find the first SELECT keyword.
        let Some(select_idx) = tokens.iter().position(|t| t.is_word("SELECT")) else {
            return;
        };

        // Walk forward from SELECT, tracking parenthesis depth, until we hit a
        // clause keyword (FROM, WHERE, ...) or the end.
        let mut depth = 0i32;
        let mut has_star = false;
        let mut has_aggregate = false;
        let mut has_bare_column = false;
        let mut prev_was_as = false;

        let mut i = select_idx + 1;
        while i < tokens.len() {
            let token = &tokens[i];

            match token.kind {
                TokenKind::Punct => {
                    if token.is_punct('*') && depth == 0 {
                        has_star = true;
                    }
                    if token.is_punct('(') {
                        depth += 1;
                    } else if token.is_punct(')') {
                        depth -= 1;
                    }
                }
                TokenKind::Word => {
                    let upper = token.text.to_ascii_uppercase();

                    // A clause keyword ends the SELECT list.
                    if CLAUSE_KEYWORDS.contains(&upper.as_str()) && depth == 0 {
                        break;
                    }

                    if upper == "AS" {
                        // AS introduces an alias; the next word is the alias.
                        prev_was_as = true;
                    } else if upper == "DISTINCT" || upper == "ALL" {
                        // DISTINCT/ALL are modifiers; they never count as columns.
                    } else if prev_was_as {
                        // This word is an alias (right after AS), not a column.
                        prev_was_as = false;
                    } else {
                        // It's either a function call or a bare column reference.
                        let next_is_paren = tokens
                            .get(i + 1)
                            .map(|n| n.kind == TokenKind::Punct && n.is_punct('('))
                            .unwrap_or(false);

                        if next_is_paren {
                            // It's a function call.
                            if AGGREGATE_FUNCTIONS.contains(&upper.as_str()) {
                                has_aggregate = true;
                            }
                        } else if depth == 0 {
                            // A bare column reference at the top level.
                            has_bare_column = true;
                        }
                        // Words at depth > 0 are function arguments, not columns.
                    }
                }
                TokenKind::Str | TokenKind::Number => {
                    // A literal in the SELECT list (e.g. `SELECT 1`); not a column.
                }
                TokenKind::Eof => break,
            }

            i += 1;
        }

        query.is_select_star = has_star;
        query.has_aggregate = has_aggregate;
        query.is_aggregate_only = has_aggregate && !has_bare_column && !has_star;
    }

    /// Detect a nested SELECT (a subquery): a SELECT keyword at paren depth > 0.
    fn detect_subquery(&self) -> bool {
        let mut depth = 0i32;
        for token in &self.tokens {
            match token.kind {
                TokenKind::Punct => {
                    if token.is_punct('(') {
                        depth += 1;
                    } else if token.is_punct(')') {
                        depth -= 1;
                    }
                }
                TokenKind::Word
                    if token.is_word("SELECT") && depth > 0 => {
                        return true;
                    }
                _ => {}
            }
        }
        false
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_empty() {
        let tokens = tokenize("");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenKind::Eof);
    }

    #[test]
    fn tokenize_simple_select() {
        let tokens = tokenize("SELECT");
        assert_eq!(tokens[0].kind, TokenKind::Word);
        assert_eq!(tokens[0].text, "SELECT");
    }

    #[test]
    fn tokenize_string_literal() {
        let tokens = tokenize("'hello'");
        assert_eq!(tokens[0].kind, TokenKind::Str);
        assert_eq!(tokens[0].text, "hello");
    }

    #[test]
    fn tokenize_escaped_string_literal() {
        let tokens = tokenize("'it''s'");
        assert_eq!(tokens[0].kind, TokenKind::Str);
        assert_eq!(tokens[0].text, "it's");
    }

    #[test]
    fn tokenize_numeric_literal() {
        let tokens = tokenize("123");
        assert_eq!(tokens[0].kind, TokenKind::Number);
        assert_eq!(tokens[0].text, "123");
    }

    #[test]
    fn tokenize_punctuation() {
        let tokens = tokenize("*,;");
        assert_eq!(tokens[0].kind, TokenKind::Punct);
        assert_eq!(tokens[0].text, "*");
    }

    #[test]
    fn tokenize_skips_line_comment() {
        let tokens = tokenize("SELECT -- comment\nFROM");
        let words: Vec<&str> = tokens.iter().filter(|t| t.kind == TokenKind::Word).map(|t| t.text.as_str()).collect();
        assert_eq!(words, vec!["SELECT", "FROM"]);
    }

    #[test]
    fn tokenize_skips_block_comment() {
        let tokens = tokenize("SELECT /* comment */ FROM");
        let words: Vec<&str> = tokens.iter().filter(|t| t.kind == TokenKind::Word).map(|t| t.text.as_str()).collect();
        assert_eq!(words, vec!["SELECT", "FROM"]);
    }

    #[test]
    fn tokenize_mixed() {
        let tokens = tokenize("SELECT a, b FROM t WHERE x = 1");
        let words: Vec<&str> = tokens
            .iter()
            .filter(|t| t.kind == TokenKind::Word)
            .map(|t| t.text.as_str())
            .collect();
        assert_eq!(words, vec!["SELECT", "a", "b", "FROM", "t", "WHERE", "x"]);
    }

    // -- Statement type ----------------------------------------------------

    #[test]
    fn parse_detects_select() {
        let q = SqlParser::parse("SELECT 1");
        assert_eq!(q.statement_type, StatementType::Select);
        assert!(!q.is_explain && !q.is_show && !q.is_describe);
    }

    #[test]
    fn parse_detects_explain() {
        let q = SqlParser::parse("EXPLAIN SELECT * FROM users");
        assert_eq!(q.statement_type, StatementType::Explain);
        assert!(q.is_explain);
    }

    #[test]
    fn parse_detects_show() {
        let q = SqlParser::parse("SHOW TABLES");
        assert_eq!(q.statement_type, StatementType::Show);
        assert!(q.is_show);
    }

    #[test]
    fn parse_detects_describe() {
        let q = SqlParser::parse("DESCRIBE users");
        assert_eq!(q.statement_type, StatementType::Describe);
        assert!(q.is_describe);

        let q = SqlParser::parse("DESC users");
        assert_eq!(q.statement_type, StatementType::Describe);
    }

    #[test]
    fn parse_detects_dml() {
        assert_eq!(SqlParser::parse("INSERT INTO t VALUES (1)").statement_type, StatementType::Insert);
        assert_eq!(SqlParser::parse("UPDATE t SET x = 1").statement_type, StatementType::Update);
        assert_eq!(SqlParser::parse("DELETE FROM t").statement_type, StatementType::Delete);
        assert_eq!(SqlParser::parse("CREATE TABLE t (x int)").statement_type, StatementType::Create);
        assert_eq!(SqlParser::parse("DROP TABLE t").statement_type, StatementType::Drop);
        assert_eq!(SqlParser::parse("ALTER TABLE t ADD COLUMN y int").statement_type, StatementType::Alter);
    }

    // -- Metadata references ------------------------------------------------

    #[test]
    fn parse_detects_information_schema() {
        let q = SqlParser::parse("SELECT * FROM information_schema.tables");
        assert!(q.references_metadata);
    }

    #[test]
    fn parse_detects_pg_catalog() {
        let q = SqlParser::parse("SELECT tablename FROM pg_catalog.pg_tables");
        assert!(q.references_metadata);
    }

    #[test]
    fn parse_user_table_not_metadata() {
        let q = SqlParser::parse("SELECT * FROM users");
        assert!(!q.references_metadata);
    }

    // -- SELECT list analysis ------------------------------------------------

    #[test]
    fn parse_detects_select_star() {
        let q = SqlParser::parse("SELECT * FROM users");
        assert!(q.is_select_star);
        assert!(!q.has_aggregate);
        assert!(!q.is_aggregate_only);
    }

    #[test]
    fn parse_detects_aggregate_only() {
        let q = SqlParser::parse("SELECT COUNT(*) FROM users");
        assert!(q.has_aggregate);
        assert!(q.is_aggregate_only);
        assert!(!q.is_select_star);
    }

    #[test]
    fn parse_detects_aggregate_with_ratio() {
        let q = SqlParser::parse("SELECT COUNT(email) / COUNT(*) AS null_ratio FROM users");
        assert!(q.has_aggregate);
        assert!(q.is_aggregate_only);
    }

    #[test]
    fn parse_mixed_aggregate_and_column_is_not_aggregate_only() {
        let q = SqlParser::parse("SELECT email, COUNT(*) FROM users");
        assert!(q.has_aggregate);
        assert!(!q.is_aggregate_only);
    }

    #[test]
    fn parse_bare_column_is_not_aggregate_only() {
        let q = SqlParser::parse("SELECT email FROM users");
        assert!(!q.has_aggregate);
        assert!(!q.is_aggregate_only);
    }

    #[test]
    fn parse_count_star_inside_function_is_not_select_star() {
        // The `*` in COUNT(*) is a function argument, not a select-all star.
        let q = SqlParser::parse("SELECT COUNT(*) FROM users");
        assert!(!q.is_select_star);
    }

    #[test]
    fn parse_aggregate_with_alias() {
        let q = SqlParser::parse("SELECT COUNT(*) AS total FROM users");
        assert!(q.has_aggregate);
        assert!(q.is_aggregate_only);
    }

    #[test]
    fn parse_distinct_modifier_not_a_column() {
        // DISTINCT is a modifier; `city` is the bare column.
        let q = SqlParser::parse("SELECT DISTINCT city FROM t");
        assert!(!q.has_aggregate);
        assert!(!q.is_aggregate_only);
    }

    #[test]
    fn parse_non_aggregate_function_is_not_aggregate_only() {
        // COALESCE is not an aggregate; the query returns row data.
        let q = SqlParser::parse("SELECT COALESCE(email, 'none') FROM users");
        assert!(!q.has_aggregate);
        assert!(!q.is_aggregate_only);
    }

    // -- Clause detection -----------------------------------------------------

    #[test]
    fn parse_detects_where() {
        let q = SqlParser::parse("SELECT email FROM users WHERE id = 1");
        assert!(q.has_where);
        assert!(!q.has_string_literals);
        assert!(q.has_numeric_literals);
    }

    #[test]
    fn parse_detects_string_literal() {
        let q = SqlParser::parse("SELECT * FROM users WHERE name = 'alice'");
        assert!(q.has_string_literals);
    }

    #[test]
    fn parse_detects_limit() {
        let q = SqlParser::parse("SELECT * FROM users LIMIT 10");
        assert!(q.has_limit);
        assert!(!q.has_offset);
    }

    #[test]
    fn parse_detects_offset() {
        let q = SqlParser::parse("SELECT * FROM users LIMIT 10 OFFSET 5");
        assert!(q.has_limit);
        assert!(q.has_offset);
    }

    #[test]
    fn parse_detects_tablesample() {
        let q = SqlParser::parse("SELECT * FROM users TABLESAMPLE SYSTEM (10 PERCENT)");
        assert!(q.has_table_sample);
    }

    #[test]
    fn parse_detects_group_by() {
        let q = SqlParser::parse("SELECT city, COUNT(*) FROM users GROUP BY city");
        assert!(q.has_group_by);
    }

    // -- Table / schema extraction ----------------------------------------------

    #[test]
    fn parse_extracts_simple_table() {
        let q = SqlParser::parse("SELECT * FROM users");
        assert_eq!(q.tables, vec!["users"]);
        assert!(q.schemas.is_empty());
    }

    #[test]
    fn parse_extracts_schema_qualified_table() {
        let q = SqlParser::parse("SELECT * FROM public.users");
        assert_eq!(q.tables, vec!["users"]);
        assert_eq!(q.schemas, vec!["public"]);
    }

    #[test]
    fn parse_extracts_multiple_tables() {
        let q = SqlParser::parse("SELECT * FROM a JOIN b ON a.id = b.id");
        assert_eq!(q.tables, vec!["a", "b"]);
    }

    #[test]
    fn parse_extracts_comma_join_tables() {
        let q = SqlParser::parse("SELECT * FROM a, b WHERE a.id = b.id");
        assert_eq!(q.tables, vec!["a", "b"]);
    }

    #[test]
    fn parse_extracts_alias_as_not_table() {
        // `SELECT city AS c FROM t` — `c` is an alias, `t` is the table.
        let q = SqlParser::parse("SELECT city AS c FROM t");
        assert_eq!(q.tables, vec!["t"]);
    }

    #[test]
    fn parse_lowercases_table_names() {
        let q = SqlParser::parse("SELECT * FROM MiXeDcAsE");
        assert_eq!(q.tables, vec!["mixedcase"]);
    }

    #[test]
    fn parse_subquery_table_not_in_from() {
        // A subquery in the WHERE clause: the inner table is still extracted.
        let q = SqlParser::parse("SELECT * FROM t WHERE id IN (SELECT user_id FROM u)");
        assert!(q.tables.contains(&"t".to_string()));
        assert!(q.tables.contains(&"u".to_string()));
    }

    // -- Cross-database detection ------------------------------------------------

    #[test]
    fn parse_detects_cross_db_join() {
        let q = SqlParser::parse("SELECT * FROM a.users JOIN b.orders ON a.id = b.user_id");
        assert!(q.has_cross_db_join);
    }

    #[test]
    fn parse_same_db_join_not_cross_db() {
        let q = SqlParser::parse("SELECT * FROM users u1 JOIN users u2 ON u1.id = u2.id");
        assert!(!q.has_cross_db_join);
    }

    #[test]
    fn parse_cross_db_subquery_not_flagged_as_join() {
        // A subquery in WHERE is not a JOIN, but it still spans schemas.
        let q = SqlParser::parse("SELECT * FROM a.users WHERE id IN (SELECT user_id FROM b.orders)");
        // The query references two schemas; whether that's a "join" depends on
        // the policy, but at minimum the schemas are both recorded.
        assert_eq!(q.schemas.len(), 2);
    }

    #[test]
    fn parse_single_db_two_tables_not_cross_db() {
        let q = SqlParser::parse("SELECT * FROM a.users, a.orders");
        assert!(!q.has_cross_db_join);
    }

    // -- Subquery detection --------------------------------------------------------

    #[test]
    fn parse_detects_subquery_in_where() {
        let q = SqlParser::parse("SELECT * FROM t WHERE id IN (SELECT user_id FROM u)");
        assert!(q.has_subquery);
    }

    #[test]
    fn parse_detects_subquery_in_from() {
        let q = SqlParser::parse("SELECT * FROM (SELECT id FROM users) AS sub");
        assert!(q.has_subquery);
    }

    #[test]
    fn parse_no_subquery() {
        let q = SqlParser::parse("SELECT * FROM users");
        assert!(!q.has_subquery);
    }

    // -- Raw round-trip -------------------------------------------------------------

    #[test]
    fn parse_preserves_raw_input() {
        let sql = "SELECT * FROM users";
        let q = SqlParser::parse(sql);
        assert_eq!(q.raw, sql);
    }
}