//! System health and snapshot orchestration.
//!
//! `domlyctl system health` reports the state of the four privilege planes
//! (memory, GPU, storage, and the AI runtime) through the [`CommandRunner`].

use std::collections::BTreeMap;

use crate::error::{DomlyError, Result};
use crate::runner::CommandRunner;

/// Reports system health.
pub struct SystemHealth {
    runner: Box<dyn CommandRunner>,
}

/// A snapshot of the system's health.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HealthReport {
    /// Total system RAM in MiB.
    pub total_ram_mib: u64,
    /// Available system RAM in MiB.
    pub available_ram_mib: u64,
    /// Swap total in MiB.
    pub total_swap_mib: u64,
    /// Swap used in MiB.
    pub used_swap_mib: u64,
    /// Whether the AI supervisor is active.
    pub ai_supervisor_active: bool,
    /// Whether the GPU is claimed.
    pub gpu_claimed: bool,
}

impl SystemHealth {
    /// Construct a reporter that drives system tools through `runner`.
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        SystemHealth { runner }
    }

    /// Report the system's health.
    pub fn health(&self) -> Result<HealthReport> {
        let meminfo = self
            .runner
            .run("cat", &["/proc/meminfo".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("cat /proc/meminfo", "read", e.to_string()))?;

        if !meminfo.success() {
            return Err(DomlyError::external("cat /proc/meminfo", "read", meminfo.stderr));
        }

        let (total_ram, available_ram, total_swap, used_swap) = parse_meminfo(&meminfo.stdout);

        let ai_status = self
            .runner
            .run("systemctl", &["--user".into(), "is-active".into(), "domly-ai-supervisor.service".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("systemctl", "is-active", e.to_string()))?;

        let ai_active = ai_status.stdout.trim() == "active";

        let gpu_claim = self
            .runner
            .run("test", &["-f".into(), "/run/domly/gpu-claim.lock".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("test", "gpu-claim", e.to_string()))?;

        Ok(HealthReport { total_ram_mib: total_ram, available_ram_mib: available_ram, total_swap_mib: total_swap, used_swap_mib: used_swap, ai_supervisor_active: ai_active, gpu_claimed: gpu_claim.success() })
    }
}

/// Parse /proc/meminfo into the four key numbers.
///
/// Malformed lines are skipped rather than erroring, so the health report
/// always returns a useful result even when /proc/meminfo is partially
/// corrupted.
fn parse_meminfo(content: &str) -> (u64, u64, u64, u64) {
    let mut total_ram = 0;
    let mut available_ram = 0;
    let mut total_swap = 0;
    let mut used_swap = 0;

    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else { continue };
        let Some(value) = parts.next() else { continue };
        let Ok(value) = value.parse::<u64>() else { continue };

        match key {
            "MemTotal:" => total_ram = value,
            "MemAvailable:" => available_ram = value,
            "SwapTotal:" => total_swap = value,
            "SwapFree:" => used_swap = total_swap.saturating_sub(value),
            _ => {}
        }
    }

    (total_ram, available_ram, total_swap, used_swap)
}