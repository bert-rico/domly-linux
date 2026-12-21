//! ai-supervisor — DomlyOS inference proxy.
//!
//! This crate is the memory-safe inference proxy: it lazily spawns
//! `llama-server` on the first request, buffers concurrent requests while the
//! backend starts, streams completions, and terminates the backend after a
//! configurable idle timeout. See docs/PLAN.md (Phase 5) and ADR-002 (Hybrid
//! Rust Allocation Strategy).
//!
//! The supervisor binds loopback only (`127.0.0.1:11434`) and a Unix control
//! socket (`/run/user/$UID/domly-ai.sock`); local inference has no external
//! egress path (AGENTS.md §4.1).

pub mod api;
pub mod audit;
pub mod config;
pub mod http;
pub mod lifecycle;
pub mod mocks;
pub mod queue;
pub mod runner;
pub mod server;
pub mod vram;

pub use config::SupervisorConfig;
pub use server::Server;