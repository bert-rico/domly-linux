//! CLI command definitions using clap.
//!
//! domlyctl is the control-plane CLI with 20 subcommands across five domains:
//! data, secret, gpu, pod, theme, ai, and system.

use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Top-level CLI arguments.
#[derive(Debug, Parser)]
#[command(name = "domlyctl", version, about = "DomlyOS control-plane CLI & config compiler")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Data workspace management.
    #[command(subcommand)]
    Data(DataCommand),

    /// Secret broker operations.
    #[command(subcommand)]
    Secret(SecretCommand),

    /// GPU VRAM arbitration.
    #[command(subcommand)]
    Gpu(GpuCommand),

    /// Disposable Podman lakehouse pods.
    #[command(subcommand)]
    Pod(PodCommand),

    /// Theme compilation.
    #[command(subcommand)]
    Theme(ThemeCommand),

    /// Local AI runtime orchestration.
    #[command(subcommand)]
    Ai(AiCommand),

    /// System health and status.
    #[command(subcommand)]
    System(SystemCommand),
}

/// `domlyctl data` subcommands.
#[derive(Debug, Subcommand)]
pub enum DataCommand {
    /// Initialize a data workspace.
    Init {
        /// Root directory for the workspace.
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}

/// `domlyctl secret` subcommands.
#[derive(Debug, Subcommand)]
pub enum SecretCommand {
    /// Execute a command with secrets injected into the environment.
    Exec {
        /// The command to run.
        #[arg(trailing_var_arg = true, required = true)]
        command: Vec<String>,

        /// Optional extra environment variables (KEY=VALUE).
        #[arg(short = 'e', long = "env")]
        env: Vec<String>,

        /// Path to the secret file.
        #[arg(long, default_value = ".sops.yaml")]
        path: PathBuf,
    },

    /// Initialize a new secret store.
    Init {
        /// Path to the secret file.
        #[arg(long, default_value = ".sops.yaml")]
        path: PathBuf,
    },

    /// List secret keys (names only, never values).
    List {
        /// Path to the secret file.
        #[arg(long, default_value = ".sops.yaml")]
        path: PathBuf,
    },

    /// Rotate a secret key.
    Rotate {
        /// The key to rotate.
        #[arg(long)]
        key: String,

        /// Path to the secret file.
        #[arg(long, default_value = ".sops.yaml")]
        path: PathBuf,
    },
}

/// `domlyctl gpu` subcommands.
#[derive(Debug, Subcommand)]
pub enum GpuCommand {
    /// Claim the GPU for a training job.
    Claim {
        /// GPU index to claim.
        #[arg(long)]
        index: usize,
    },

    /// Release the GPU after a training job.
    Release {
        /// GPU index to release.
        #[arg(long)]
        index: usize,
    },

    /// Query GPU status.
    Status {
        /// GPU index to query.
        #[arg(long)]
        index: usize,
    },
}

/// `domlyctl pod` subcommands.
#[derive(Debug, Subcommand)]
pub enum PodCommand {
    /// Launch a pod for the given template.
    Up {
        /// Template name (e.g. postgres-pgvector).
        template: String,
    },

    /// Stop the pod with the given name.
    Down {
        /// Pod name to stop.
        name: String,
    },

    /// List running pods.
    List,
}

/// `domlyctl theme` subcommands.
#[derive(Debug, Subcommand)]
pub enum ThemeCommand {
    /// Apply a theme across the system.
    Apply {
        /// Token directory (defaults to ~/.config/domly/themes).
        #[arg(long)]
        tokens: Option<PathBuf>,

        /// Output directory for compiled configs.
        #[arg(long)]
        output: Option<PathBuf>,

        /// Validate without writing.
        #[arg(long)]
        dry_run: bool,
    },
}

/// `domlyctl ai` subcommands.
#[derive(Debug, Subcommand)]
pub enum AiCommand {
    /// Recommend a model for the hardware.
    Recommend,

    /// Install a model.
    Install {
        /// Model name (e.g. llama3.2:3b-instruct-q4_k_m).
        model: String,
    },

    /// List installed models.
    List,

    /// Remove a model.
    Remove {
        /// Model name to remove.
        model: String,
    },

    /// Start the AI runtime.
    Start,

    /// Stop the AI runtime.
    Stop,

    /// Report AI runtime status.
    Status,

    /// Idle-unload AI models (release GPU VRAM).
    IdleUnload,
}

/// `domlyctl system` subcommands.
#[derive(Debug, Subcommand)]
pub enum SystemCommand {
    /// Report system health.
    Health,

    /// Report the power state and the adaptive shell profile in effect.
    Power,
}

impl Command {
    /// Parse environment variables from KEY=VALUE strings.
    pub fn parse_env_vars(env: &[String]) -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        for entry in env {
            if let Some((key, value)) = entry.split_once('=') {
                map.insert(key.to_string(), value.to_string());
            }
        }
        map
    }
}