//! os-mcp-server — DomlyOS Agent & Data Bridge.
//!
//! This crate is the memory-safe MCP bridge: it exposes typed read-only OS
//! diagnostics tools, enforces the **Schema-Only Data Firewall (DomGate)** on
//! local datasets and databases, and routes config-patch diffs through
//! interactive polkit authorization before any atomic application.
//!
//! The server binds loopback only and a per-user Unix socket; local agents
//! have no external network egress path (AGENTS.md §4.1).
//!
//! See docs/PLAN.md (Phase 6) and ADR-004 (Schema-Only MCP Data Firewall).

pub mod audit;
pub mod config;
pub mod consent;
pub mod error;
pub mod firewall;
pub mod mcp;
pub mod mocks;
pub mod policy;
pub mod polkit;
pub mod server;
pub mod sql;
pub mod tools;

pub use error::OsMcpError;