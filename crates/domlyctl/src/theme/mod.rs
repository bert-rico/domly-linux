//! Declarative theme system: tokens and the atomic compiler.
//!
//! - [`tokens`] — the data-only primitives (palette, typography, spacing,
//!   effects) and their validation.
//! - [`compiler`] — compiles a token set into per-app config files, atomically.

pub mod tokens;
pub mod compiler;

pub use tokens::{TokenSet, load_token_set};
pub use compiler::{ThemeCompiler, CompileReport, ValidationReport};