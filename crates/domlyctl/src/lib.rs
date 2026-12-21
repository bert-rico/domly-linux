//! domlyctl — DomlyOS control-plane CLI & config compiler.
//!
//! This crate is the memory-safe control plane: it validates and compiles
//! data-only TOML/JSON themes atomically across apps, orchestrates Btrfs
//! snapshots, GPU VRAM claims, disposable Podman lakehouse templates, and
//! SOPS/age in-memory secret injection. See docs/PLAN.md (Phase 3) and
//! ADR-002 (Hybrid Rust Allocation Strategy) / ADR-003 (Zero-Plaintext
//! Secret Broker).

pub mod error;
pub mod runner;
pub mod secret;
pub mod testing;
pub mod theme;
pub mod orchestrator;
pub mod cli;

pub use error::{DomlyError, Result};