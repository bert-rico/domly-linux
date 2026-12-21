//! GPU VRAM arbitration.
//!
//! `domlyctl gpu claim` / `release` / `status` orchestrate the GPU between
//! local LLM inference (llama-server) and training or analytical jobs. The
//! control plane never touches the GPU directly — it drives the vendor tools
//! (nvidia-smi) and the systemd slice layout through the [`CommandRunner`].

use std::collections::BTreeMap;

use crate::error::{DomlyError, Result};
use crate::runner::CommandRunner;

/// Manages GPU VRAM claims and status.
pub struct GpuManager {
    runner: Box<dyn CommandRunner>,
}

/// A snapshot of one GPU's status.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GpuStatus {
    /// GPU index.
    pub index: usize,
    /// GPU model name.
    pub model: String,
    /// Total VRAM in MiB.
    pub total_vram_mib: u64,
    /// Used VRAM in MiB.
    pub used_vram_mib: u64,
    /// GPU utilization percentage.
    pub utilization_percent: u32,
}

impl GpuManager {
    /// Construct a manager that drives GPU tools through `runner`.
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        GpuManager { runner }
    }

    /// Claim the GPU for a training job.
    ///
    /// This unloads llama-server cleanly so the GPU VRAM is freed before the
    /// job starts.
    pub fn claim(&self, gpu_index: usize) -> Result<GpuStatus> {
        let status = self.query(gpu_index)?;

        // Unload the AI supervisor so it releases the GPU.
        let output = self
            .runner
            .run("systemctl", &["--user".into(), "stop".into(), "domly-ai-supervisor.service".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("systemctl", "stop ai-supervisor", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("systemctl", "stop ai-supervisor", output.stderr));
        }

        Ok(status)
    }

    /// Release the GPU after a training job.
    ///
    /// This restarts the AI supervisor so the GPU is available again.
    pub fn release(&self, gpu_index: usize) -> Result<GpuStatus> {
        let output = self
            .runner
            .run("systemctl", &["--user".into(), "start".into(), "domly-ai-supervisor.service".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("systemctl", "start ai-supervisor", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("systemctl", "start ai-supervisor", output.stderr));
        }

        self.query(gpu_index)
    }

    /// Query the status of a GPU.
    pub fn query(&self, gpu_index: usize) -> Result<GpuStatus> {
        let output = self
            .runner
            .run(
                "nvidia-smi",
                &["--query-gpu=index,name,memory.total,memory.used,utilization.gpu".into(), "--format=csv,noheader,nounits".into()],
                &BTreeMap::new(),
            )
            .map_err(|e| DomlyError::external("nvidia-smi", "query", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("nvidia-smi", "query", output.stderr));
        }

        let mut statuses = Vec::new();
        for line in output.stdout.lines() {
            let mut fields = line.split(',').map(|s| s.trim());
            let parse_u64 = |field: Option<&str>| -> Result<u64> {
                field
                    .and_then(|value| value.parse::<u64>().ok())
                    .ok_or_else(|| DomlyError::external("nvidia-smi", "parse", "not a number"))
            };

            let iter = fields.by_ref();
            let index: usize = iter
                .next()
                .and_then(|value| value.parse::<usize>().ok())
                .ok_or_else(|| DomlyError::external("nvidia-smi", "parse GPU index", "invalid input"))?;
            let model = iter.next().unwrap_or("").to_string();
            let total_vram_mib: u64 = parse_u64(iter.next())?;
            let used_vram_mib: u64 = parse_u64(iter.next())?;
            let utilization_percent: u32 = iter
                .next()
                .and_then(|value| value.split('(').next())
                .and_then(|value| value.trim().parse::<u32>().ok())
                .unwrap_or(0);

            statuses.push(GpuStatus { index, model, total_vram_mib, used_vram_mib, utilization_percent });
        }

        statuses.into_iter().find(|status| status.index == gpu_index).ok_or(DomlyError::GpuUnassigned { index: gpu_index })
    }

    /// List the status of all GPUs.
    pub fn list(&self) -> Result<Vec<GpuStatus>> {
        let output = self
            .runner
            .run(
                "nvidia-smi",
                &["--query-gpu=index,name,memory.total,memory.used,utilization.gpu".into(), "--format=csv,noheader,nounits".into()],
                &BTreeMap::new(),
            )
            .map_err(|e| DomlyError::external("nvidia-smi", "query", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("nvidia-smi", "query", output.stderr));
        }

        let mut statuses = Vec::new();
        for line in output.stdout.lines() {
            let mut fields = line.split(',').map(|s| s.trim());
            let parse_u64 = |field: Option<&str>| -> Result<u64> {
                field
                    .and_then(|value| value.parse::<u64>().ok())
                    .ok_or_else(|| DomlyError::external("nvidia-smi", "parse", "not a number"))
            };

            let iter = fields.by_ref();
            let index: usize = iter
                .next()
                .and_then(|value| value.parse::<usize>().ok())
                .ok_or_else(|| DomlyError::external("nvidia-smi", "parse GPU index", "invalid input"))?;
            let model = iter.next().unwrap_or("").to_string();
            let total_vram_mib: u64 = parse_u64(iter.next())?;
            let used_vram_mib: u64 = parse_u64(iter.next())?;
            let utilization_percent: u32 = iter
                .next()
                .and_then(|value| value.split('(').next())
                .and_then(|value| value.trim().parse::<u32>().ok())
                .unwrap_or(0);

            statuses.push(GpuStatus { index, model, total_vram_mib, used_vram_mib, utilization_percent });
        }

        Ok(statuses)
    }
}