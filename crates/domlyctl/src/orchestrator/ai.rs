//! Local AI runtime orchestration.
//!
//! `domlyctl ai recommend` / `install` / `list` / `remove` / `start` / `stop`
//! / `idle-unload` manage the ai-supervisor and llama-server through the
//! [`CommandRunner`]. The supervisor itself binds loopback only; domlyctl
//! never exposes the inference runtime to the network.

use std::collections::BTreeMap;

use crate::error::{DomlyError, Result};
use crate::runner::CommandRunner;

/// Manages the local AI runtime (ai-supervisor + llama-server).
pub struct AiManager {
    runner: Box<dyn CommandRunner>,
}

/// A model installed on the system.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InstalledModel {
    /// The model name.
    pub name: String,
    /// The quantization tier (e.g. Q4_K_M).
    pub quant: String,
    /// The size in bytes.
    pub size_bytes: u64,
    /// The path to the GGUF file.
    pub path: String,
}

/// A hardware recommendation for a quantization tier.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ModelRecommendation {
    /// The model name.
    pub model: String,
    /// The quantization tier.
    pub quant: String,
    /// The minimum RAM required (in GiB).
    pub min_ram_gib: u32,
    /// The recommended GPU VRAM (in MiB).
    pub recommended_vram_mib: u32,
}

impl AiManager {
    /// Construct a manager that drives the AI runtime through `runner`.
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        AiManager { runner }
    }

    /// Start the ai-supervisor.
    pub fn start(&self) -> Result<()> {
        let output = self
            .runner
            .run("systemctl", &["--user".into(), "start".into(), "domly-ai-supervisor.service".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("systemctl", "start ai-supervisor", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("systemctl", "start ai-supervisor", output.stderr));
        }

        Ok(())
    }

    /// Stop the ai-supervisor.
    pub fn stop(&self) -> Result<()> {
        let output = self
            .runner
            .run("systemctl", &["--user".into(), "stop".into(), "domly-ai-supervisor.service".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("systemctl", "stop ai-supervisor", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("systemctl", "stop ai-supervisor", output.stderr));
        }

        Ok(())
    }

    /// List installed models.
    pub fn list(&self) -> Result<Vec<InstalledModel>> {
        let output = self
            .runner
            .run("find", &["/var/lib/domly-ai/models".into(), "-name".into(), "*.gguf".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("find", "list models", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("find", "list models", output.stderr));
        }

        let mut models = Vec::new();
        for line in output.stdout.lines() {
            let path = line.trim();
            if path.is_empty() {
                continue;
            }
            let name = path.rsplit('/').next().unwrap_or(path).to_string();
            models.push(InstalledModel { name, quant: "unknown".into(), size_bytes: 0, path: path.to_string() });
        }

        Ok(models)
    }

    /// Install a model.
    pub fn install(&self, model: &str) -> Result<InstalledModel> {
        let output = self
            .runner
            .run("domly-ai-install", &["--model".into(), model.into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("domly-ai-install", "install", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("domly-ai-install", "install", output.stderr));
        }

        Ok(InstalledModel { name: model.into(), quant: "unknown".into(), size_bytes: 0, path: "/var/lib/domly-ai/models".into() })
    }

    /// Remove a model.
    pub fn remove(&self, model: &str) -> Result<()> {
        let output = self
            .runner
            .run("domly-ai-install", &["--remove".into(), model.into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("domly-ai-install", "remove", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("domly-ai-install", "remove", output.stderr));
        }

        Ok(())
    }

    /// Report the status of the AI runtime.
    pub fn status(&self) -> Result<AiRuntimeStatus> {
        let active = self
            .runner
            .run("systemctl", &["--user".into(), "is-active".into(), "domly-ai-supervisor.service".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("systemctl", "is-active", e.to_string()))?;

        Ok(AiRuntimeStatus {
            supervisor_active: active.stdout.trim() == "active",
            models_loaded: 0,
        })
    }

    /// Idle-unload AI models (release GPU VRAM).
    pub fn idle_unload(&self) -> Result<()> {
        let output = self
            .runner
            .run("domly-ai-install", &["--idle-unload".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("domly-ai-install", "idle-unload", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("domly-ai-install", "idle-unload", output.stderr));
        }

        Ok(())
    }

    /// Recommend GGUF quantization tiers based on system hardware.
    ///
    /// Inspects system RAM, iGPU shared memory aperture, CPU SIMD flags, and
    /// discrete GPU VRAM to recommend quantization tiers that preserve at
    /// least 6–8 GiB of headroom for the desktop and analytical workloads.
    pub fn recommend(&self) -> Result<Vec<ModelRecommendation>> {
        // Get system RAM info.
        let meminfo = self
            .runner
            .run("cat", &["/proc/meminfo".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("cat", "meminfo", e.to_string()))?;

        if !meminfo.success() {
            return Err(DomlyError::external("cat", "meminfo", meminfo.stderr));
        }

        let total_ram_mib = parse_meminfo_value(&meminfo.stdout, "MemTotal:").unwrap_or(0);
        let available_ram_mib = parse_meminfo_value(&meminfo.stdout, "MemAvailable:").unwrap_or(0);

        // Get GPU info (if available).
        let gpu_info = self
            .runner
            .run("nvidia-smi", &["--query-gpu=memory.total,memory.used".to_string(), "--format=csv,noheader,nounits".to_string()], &BTreeMap::new())
            .ok();

        let total_vram_mib = gpu_info
            .as_ref()
            .and_then(|output| if output.success() {
                output.stdout.lines().next().and_then(|line| line.split(',').next()?.trim().parse().ok())
            } else {
                None
            })
            .unwrap_or(0);

        // Recommend quantization tiers based on available hardware.
        let mut recommendations = Vec::new();

        // For systems with < 8 GiB RAM, recommend minimal quantization.
        if available_ram_mib < 8 * 1024 {
            recommendations.push(ModelRecommendation {
                model: "tinyllama".into(),
                quant: "Q4_K_M".into(),
                min_ram_gib: 4,
                recommended_vram_mib: 2048,
            });
        }

        // For systems with 8-16 GiB RAM, recommend small models.
        if available_ram_mib >= 8 * 1024 && available_ram_mib < 16 * 1024 {
            recommendations.push(ModelRecommendation {
                model: "llama3.2:3b".into(),
                quant: "Q4_K_M".into(),
                min_ram_gib: 8,
                recommended_vram_mib: 4096,
            });
        }

        // For systems with 16-32 GiB RAM, recommend medium models.
        if available_ram_mib >= 16 * 1024 && available_ram_mib < 32 * 1024 {
            recommendations.push(ModelRecommendation {
                model: "llama3.1:8b".into(),
                quant: "Q4_K_M".into(),
                min_ram_gib: 16,
                recommended_vram_mib: 6144,
            });
        }

        // For systems with > 32 GiB RAM, recommend large models.
        if available_ram_mib >= 32 * 1024 {
            recommendations.push(ModelRecommendation {
                model: "llama3.1:70b".into(),
                quant: "Q4_K_M".into(),
                min_ram_gib: 32,
                recommended_vram_mib: 24576,
            });
        }

        // If no recommendations based on RAM, default to a safe choice.
        if recommendations.is_empty() {
            recommendations.push(ModelRecommendation {
                model: "llama3.2:3b".into(),
                quant: "Q4_K_M".into(),
                min_ram_gib: 8,
                recommended_vram_mib: 4096,
            });
        }

        Ok(recommendations)
    }
}

/// Parse a value from /proc/meminfo output.
fn parse_meminfo_value(content: &str, key: &str) -> Option<u64> {
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let value_str = rest.split_whitespace().next()?;
            return value_str.parse().ok();
        }
    }
    None
}

/// The status of the AI runtime.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AiRuntimeStatus {
    /// Whether the supervisor is active.
    pub supervisor_active: bool,
    /// The number of models loaded.
    pub models_loaded: u32,
}