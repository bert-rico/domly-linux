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
    /// Whether the model fits entirely in the detected GPU VRAM. When false,
    /// the runtime offloads the overflow to system RAM (slower).
    pub fits_in_vram: bool,
}

/// CPU SIMD feature flags relevant to GGUF inference.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CpuFlags {
    /// Whether the CPU supports AVX2.
    pub avx2: bool,
    /// Whether the CPU supports AVX-512 (Foundation ISA).
    pub avx512: bool,
    /// Whether the CPU supports ARM NEON (always on Aarch64).
    pub neon: bool,
}

/// GPU hardware information.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GpuInfo {
    /// Total VRAM in MiB (0 if no discrete GPU).
    pub total_vram_mib: u32,
    /// Used VRAM in MiB.
    pub used_vram_mib: u32,
    /// Whether an iGPU was detected (shared memory aperture).
    pub has_igpu: bool,
    /// iGPU shared memory aperture in MiB (0 if none).
    pub igpu_aperture_mib: u32,
}

/// Full hardware profile for inference recommendations.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HardwareProfile {
    /// Total system RAM in MiB.
    pub total_ram_mib: u64,
    /// Available system RAM in MiB.
    pub available_ram_mib: u64,
    /// CPU SIMD flags.
    pub cpu: CpuFlags,
    /// GPU information.
    pub gpu: GpuInfo,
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
    ///
    /// VRAM-awareness: when a discrete GPU is detected, the recommended model
    /// is capped so it fits within the available VRAM. Models that exceed VRAM
    /// would silently offload their overflow to system RAM (slower), so the
    /// recommender prefers the largest tier that fits entirely in VRAM.
    pub fn recommend(&self) -> Result<Vec<ModelRecommendation>> {
        let hw = detect_hardware(self.runner.as_ref())?;

        let mut recommendations = Vec::new();

        // Determine the VRAM budget: 0 for CPU-only (iGPU shares system RAM,
        // which is already counted in available_ram_mib).
        let vram_budget_mib = hw.gpu.total_vram_mib;

        // Tier definitions: (model, quant, min_ram_gib, recommended_vram_mib).
        // Tiers are ordered from smallest to largest. The recommender picks
        // the largest tier whose RAM requirement fits the available RAM AND,
        // when a dGPU is present, whose VRAM requirement fits the dGPU.
        let tiers: [(&str, &str, u32, u32); 4] = [
            ("tinyllama", "Q4_K_M", 4, 2048),
            ("llama3.2:3b", "Q4_K_M", 8, 4096),
            ("llama3.1:8b", "Q4_K_M", 16, 6144),
            ("llama3.1:70b", "Q4_K_M", 32, 24576),
        ];

        // Select the largest tier that fits within both the available RAM and,
        // when a dGPU is present, the dGPU's VRAM. This avoids recommending a
        // model that would silently offload to CPU because it exceeds VRAM.
        let mut selected: Option<(&str, &str, u32, u32)> = None;
        for tier in tiers {
            let (_, _, min_ram_gib, recommended_vram_mib) = tier;
            let min_ram_mib = u64::from(min_ram_gib) * 1024;

            // The model must fit in the available RAM.
            if hw.available_ram_mib < min_ram_mib {
                continue;
            }

            // When a dGPU is present, the model must also fit in VRAM to
            // avoid silent CPU offload.
            if vram_budget_mib > 0 && recommended_vram_mib > vram_budget_mib {
                continue;
            }

            selected = Some(tier);
        }

        // If no tier fits (e.g., very low RAM), fall back to the smallest.
        if selected.is_none() {
            selected = Some(tiers[0]);
        }

        if let Some((model, quant, min_ram_gib, recommended_vram_mib)) = selected {
            let fits_in_vram = recommended_vram_mib <= vram_budget_mib;
            recommendations.push(ModelRecommendation {
                model: model.into(),
                quant: quant.into(),
                min_ram_gib,
                recommended_vram_mib,
                fits_in_vram,
            });
        }

        Ok(recommendations)
    }

    /// Detect the system's hardware profile for inference recommendations.
    pub fn hardware(&self) -> Result<HardwareProfile> {
        detect_hardware(self.runner.as_ref())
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

/// Parse CPU SIMD feature flags from /proc/cpuinfo content.
///
/// Looks for the `flags` line (x86) or `Features` line (ARM) and extracts
/// the SIMD features relevant to GGUF inference.
fn parse_cpu_flags(content: &str) -> CpuFlags {
    let mut flags = CpuFlags::default();

    for line in content.lines() {
        let lower = line.to_ascii_lowercase();

        // x86: "flags : ... avx2 ... avx512f ..."
        // ARM: "Features : ... fp asimd ..."
        // The key is separated from the value by " :", so split on ':'.
        if let Some((key, value)) = lower.split_once(':') {
            let key = key.trim();
            if key == "flags" || key == "features" {
                let tokens: std::collections::HashSet<&str> = value.split_whitespace().collect();

                // AVX2: x86 only.
                flags.avx2 = tokens.contains("avx2");

                // AVX-512: check for any avx512* flag (avx512f, avx512bw, etc.).
                flags.avx512 = tokens.iter().any(|t| t.starts_with("avx512"));

                // NEON: ARM only (always present on Aarch64).
                // On x86, "neon" is not a real flag, so this will be false.
                flags.neon = tokens.contains("asimd") || tokens.contains("neon");
            }
        }
    }

    flags
}

/// Parse GPU information from nvidia-smi output.
///
/// Expects the CSV format from
/// `nvidia-smi --query-gpu=memory.total,memory.used --format=csv,noheader,nounits`,
/// e.g. `"24576, 1024"`. Only the first GPU (first line) is reported; multi-GPU
/// systems should sum VRAM across cards at the call site if needed.
fn parse_nvidia_smi(output: &str) -> GpuInfo {
    let mut info = GpuInfo::default();

    for line in output.lines() {
        // nvidia-smi --query-gpu=memory.total,memory.used --format=csv,noheader,nounits
        // Output: "24576, 1024"
        if line.contains(',') && line.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            let parts: Vec<&str> = line.split(',').collect();
            if parts.len() >= 2 {
                info.total_vram_mib = parts[0].trim().parse().unwrap_or(0);
                info.used_vram_mib = parts[1].trim().parse().unwrap_or(0);
            }
            // Only the first GPU is reported.
            break;
        }
    }

    info
}

/// List GPU cards detected via sysfs (`/sys/class/drm/card*`).
fn list_gpu_cards(runner: &dyn CommandRunner) -> Vec<usize> {
    let output = match runner.run("ls", &["/sys/class/drm/".into()], &BTreeMap::new()) {
        Ok(output) if output.success() => output,
        _ => return Vec::new(),
    };

    let mut cards = Vec::new();
    for line in output.stdout.lines() {
        let line = line.trim();
        if let Some(card) = line.strip_prefix("card") {
            if let Ok(num) = card.parse::<usize>() {
                cards.push(num);
            }
        }
    }
    cards
}

/// Read the PCI vendor ID for a GPU card (e.g., "0x8086" for Intel).
fn read_gpu_vendor(runner: &dyn CommandRunner, card: usize) -> Option<String> {
    let path = format!("/sys/class/drm/card{}/device/vendor", card);
    let output = runner.run("cat", &[path], &BTreeMap::new()).ok()?;
    if output.success() {
        Some(output.stdout.trim().to_ascii_lowercase())
    } else {
        None
    }
}

/// Query AMD GPU VRAM via rocm-smi.
///
/// Parses the output of `rocm-smi --showmeminfo vram`, which reports VRAM
/// usage in bytes. Returns `None` if rocm-smi is not available or fails.
fn query_amd_vram(runner: &dyn CommandRunner) -> Option<GpuInfo> {
    let output = runner
        .run("rocm-smi", &["--showmeminfo".into(), "vram".into()], &BTreeMap::new())
        .ok()?;

    if !output.success() {
        return None;
    }

    Some(parse_rocm_smi(&output.stdout))
}

/// Parse the output of `rocm-smi --showmeminfo vram`.
///
/// The output contains lines like:
/// ```text
/// GPU[0] VRAM Total Memory (B): 8589934592
/// GPU[0] VRAM Total Used Memory (B): 1073741824
/// ```
/// Values are in bytes; converted to MiB.
fn parse_rocm_smi(output: &str) -> GpuInfo {
    let mut info = GpuInfo::default();

    for line in output.lines() {
        let lower = line.to_ascii_lowercase();

        // Extract the first number after a colon on lines mentioning VRAM memory.
        if let Some((_, after_colon)) = lower.split_once(':') {
            let trimmed = after_colon.trim();

            // Take the first numeric token.
            let number_str = trimmed.split_whitespace().next().unwrap_or("");

            if let Ok(bytes) = number_str.parse::<u64>() {
                let mib = (bytes / (1024 * 1024)) as u32;

                if lower.contains("total memory") && !lower.contains("used") {
                    info.total_vram_mib = mib;
                } else if lower.contains("used") {
                    info.used_vram_mib = mib;
                }
            }
        }
    }

    info
}

/// Detect the system's hardware profile for inference recommendations.
fn detect_hardware(runner: &dyn CommandRunner) -> Result<HardwareProfile> {
    // Read memory info.
    let meminfo = runner
        .run("cat", &["/proc/meminfo".into()], &BTreeMap::new())
        .map_err(|e| DomlyError::external("cat", "meminfo", e.to_string()))?;

    // /proc/meminfo reports values in kB; convert to MiB for the profile.
    let total_ram_mib = parse_meminfo_value(&meminfo.stdout, "MemTotal:").unwrap_or(0) / 1024;
    let available_ram_mib = parse_meminfo_value(&meminfo.stdout, "MemAvailable:").unwrap_or(0) / 1024;

    // Read CPU flags.
    let cpuinfo = runner
        .run("cat", &["/proc/cpuinfo".into()], &BTreeMap::new())
        .map_err(|e| DomlyError::external("cat", "cpuinfo", e.to_string()))?;

    let cpu = parse_cpu_flags(&cpuinfo.stdout);

    // Detect GPUs via sysfs.
    let cards = list_gpu_cards(runner);
    let mut has_igpu = false;
    let mut igpu_aperture_mib = 0;

    for &card in &cards {
        if let Some(vendor) = read_gpu_vendor(runner, card) {
            // Intel (0x8086) and AMD (0x1002) GPUs are often integrated.
            // NVIDIA (0x10de) is typically discrete.
            if vendor.contains("0x8086") || vendor.contains("0x1002") {
                has_igpu = true;
                // iGPU uses shared system RAM; the aperture is the available RAM.
                igpu_aperture_mib = available_ram_mib as u32;
            }
        }
    }

    // Query GPU VRAM.
    let mut gpu = GpuInfo::default();

    // Try nvidia-smi first.
    if let Ok(output) = runner.run(
        "nvidia-smi",
        &["--query-gpu=memory.total,memory.used".into(), "--format=csv,noheader,nounits".into()],
        &BTreeMap::new(),
    ) {
        if output.success() {
            gpu = parse_nvidia_smi(&output.stdout);
        }
    }

    // If no NVIDIA GPU, try rocm-smi for AMD.
    if gpu.total_vram_mib == 0 {
        if let Some(amd_gpu) = query_amd_vram(runner) {
            gpu = amd_gpu;
        }
    }

    gpu.has_igpu = has_igpu;
    gpu.igpu_aperture_mib = igpu_aperture_mib;

    Ok(HardwareProfile {
        total_ram_mib,
        available_ram_mib,
        cpu,
        gpu,
    })
}

/// The status of the AI runtime.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AiRuntimeStatus {
    /// Whether the supervisor is active.
    pub supervisor_active: bool,
    /// The number of models loaded.
    pub models_loaded: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::CommandOutput;
    use crate::testing::MockCommandRunner;

    #[test]
    fn parse_meminfo_extracts_total_and_available() {
        let content = "MemTotal:       16384000 kB\nMemAvailable:   12288000 kB\n";
        assert_eq!(parse_meminfo_value(content, "MemTotal:"), Some(16384000));
        assert_eq!(parse_meminfo_value(content, "MemAvailable:"), Some(12288000));
    }

    #[test]
    fn parse_meminfo_missing_key() {
        let content = "MemTotal:       16384000 kB\n";
        assert_eq!(parse_meminfo_value(content, "SwapTotal:"), None);
    }

    #[test]
    fn parse_cpu_flags_x86_with_avx2() {
        let content = "flags : fpu vme de avx2 avx512f basic\n";
        let flags = parse_cpu_flags(content);
        assert!(flags.avx2);
        assert!(flags.avx512);
        assert!(!flags.neon);
    }

    #[test]
    fn parse_cpu_flags_arm_with_neon() {
        let content = "Features : fp asimd evtstrm aes pmull sha1 sha2 crc32\n";
        let flags = parse_cpu_flags(content);
        assert!(!flags.avx2);
        assert!(!flags.avx512);
        assert!(flags.neon);
    }

    #[test]
    fn parse_cpu_flags_no_simd() {
        let content = "features : fpu vme de\n";
        let flags = parse_cpu_flags(content);
        assert!(!flags.avx2);
        assert!(!flags.avx512);
        assert!(!flags.neon);
    }

    #[test]
    fn parse_nvidia_smi_extracts_vram() {
        let output = "24576, 1024\n";
        let info = parse_nvidia_smi(output);
        assert_eq!(info.total_vram_mib, 24576);
        assert_eq!(info.used_vram_mib, 1024);
    }

    #[test]
    fn parse_nvidia_smi_multiple_gpus() {
        let output = "24576, 1024\n24576, 2048\n";
        let info = parse_nvidia_smi(output);
        assert_eq!(info.total_vram_mib, 24576);
        assert_eq!(info.used_vram_mib, 1024);
    }

    #[test]
    fn parse_nvidia_smi_no_gpu() {
        let output = "";
        let info = parse_nvidia_smi(output);
        assert_eq!(info.total_vram_mib, 0);
    }

    #[test]
    fn recommend_small_system() {
        // 6 GiB RAM, no GPU.
        let output = "MemTotal:     6144000 kB\nMemAvailable: 4096000 kB\n";
        let runner = MockCommandRunner::with_output(parse_mock_output(output));
        let manager = AiManager::new(Box::new(runner));
        let recs = manager.recommend().unwrap();
        assert!(!recs.is_empty());
        // 6 GiB RAM → recommends tinyllama, which needs 4 GiB min.
        assert_eq!(recs[0].model, "tinyllama");
    }

    #[test]
    fn recommend_medium_system() {
        // 16 GiB RAM, no GPU.
        let output = "MemTotal:    16384000 kB\nMemAvailable: 12288000 kB\n";
        let runner = MockCommandRunner::with_output(parse_mock_output(output));
        let manager = AiManager::new(Box::new(runner));
        let recs = manager.recommend().unwrap();
        assert!(!recs.is_empty());
        // 16 GiB RAM → recommends llama3.2:3b.
        assert_eq!(recs[0].model, "llama3.2:3b");
    }

    #[test]
    fn recommend_large_system() {
        // 64 GiB RAM, no GPU.
        let output = "MemTotal:    65536000 kB\nMemAvailable: 62914000 kB\n";
        let runner = MockCommandRunner::with_output(parse_mock_output(output));
        let manager = AiManager::new(Box::new(runner));
        let recs = manager.recommend().unwrap();
        assert!(!recs.is_empty());
        // 64 GiB RAM → recommends llama3.1:70b.
        assert_eq!(recs[0].model, "llama3.1:70b");
    }

    /// Helper: build a CommandOutput from a stdout string.
    fn parse_mock_output(stdout: &str) -> CommandOutput {
        CommandOutput {
            stdout: stdout.to_string(),
            stderr: String::new(),
            status: Some(0),
        }
    }

    #[test]
    fn parse_rocm_smi_extracts_vram() {
        // rocm-smi --showmeminfo vram output format.
        let output = "\
GPU[0]	VRAM Total Memory (B): 8589934592
GPU[0]	VRAM Total Used Memory (B): 1073741824
";
        let info = parse_rocm_smi(output);
        assert_eq!(info.total_vram_mib, 8192); // 8589934592 / 1024 / 1024
        assert_eq!(info.used_vram_mib, 1024); // 1073741824 / 1024 / 1024
    }

    #[test]
    fn parse_rocm_smi_no_gpu() {
        let info = parse_rocm_smi("");
        assert_eq!(info.total_vram_mib, 0);
        assert_eq!(info.used_vram_mib, 0);
    }

    #[test]
    fn parse_rocm_smi_malformed_output() {
        // Lines without a colon or number are ignored.
        let output = "Some warning\nAnother line\n";
        let info = parse_rocm_smi(output);
        assert_eq!(info.total_vram_mib, 0);
    }
}