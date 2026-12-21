//! GPU VRAM management via nvidia-smi.
//!
//! The supervisor queries VRAM usage to report backend status and to enforce
//! limits when the GPU is shared with training or analytical jobs. VRAM
//! release happens by terminating the `llama-server` process (see
//! [`crate::lifecycle`]); this module provides the query side.
//!
//! The I/O (running nvidia-smi) is isolated behind the [`CommandRunner`] trait
//! so the VRAM logic can be verified without a real GPU.

use crate::runner::CommandRunner;

/// Raised when a VRAM query fails.
#[derive(Debug, thiserror::Error)]
pub enum VramError {
    /// nvidia-smi could not be run.
    #[error("nvidia-smi error: {0}")]
    Query(String),

    /// nvidia-smi returned unexpected output.
    #[error("unexpected nvidia-smi output")]
    Output,

    /// No GPU was detected.
    #[error("no GPU detected")]
    NoGpu,
}

/// Result of a VRAM query.
pub type Result<T> = std::result::Result<T, VramError>;

/// Information about a single GPU's VRAM.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VramInfo {
    /// GPU index.
    pub index: usize,
    /// GPU model name.
    pub model: String,
    /// Total VRAM in MiB.
    pub total_mib: u64,
    /// Used VRAM in MiB.
    pub used_mib: u64,
    /// Free VRAM in MiB.
    pub free_mib: u64,
    /// GPU utilization percentage.
    pub utilization_percent: u32,
}

impl VramInfo {
    /// Whether the GPU has any VRAM allocated.
    pub fn has_allocation(&self) -> bool {
        self.used_mib > 0
    }

    /// Whether the GPU is essentially idle (low utilization).
    pub fn is_idle(&self) -> bool {
        self.used_mib == 0 || self.utilization_percent < 10
    }
}

/// Manages GPU VRAM queries and limit enforcement.
///
/// The manager runs nvidia-smi through the [`CommandRunner`] trait so the
/// logic can be tested without a real GPU.
pub struct VramManager {
    runner: Box<dyn CommandRunner>,
}

impl VramManager {
    /// Create a new manager with the given runner.
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        Self { runner }
    }

    /// Query VRAM usage for a specific GPU.
    ///
    /// The `index` parameter is the GPU index (0 for the first GPU).
    pub fn query(&self, index: usize) -> Result<VramInfo> {
        let output = self
            .runner
            .run(
                "nvidia-smi",
                &[
                    "--query-gpu=index,name,memory.total,memory.used,utilization.gpu".to_string(),
                    "--format=csv,noheader,nounits".to_string(),
                ],
                &std::collections::BTreeMap::new(),
            )
            .map_err(|e| VramError::Query(e.to_string()))?;

        if !output.success() {
            return Err(VramError::Query(output.stderr));
        }

        let mut statuses = Vec::new();
        for line in output.stdout.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let info = Self::parse_line(line)?;
            statuses.push(info);
        }

        statuses
            .into_iter()
            .find(|status| status.index == index)
            .ok_or(VramError::NoGpu)
    }

    /// List VRAM usage for all GPUs.
    pub fn list(&self) -> Result<Vec<VramInfo>> {
        let output = self
            .runner
            .run(
                "nvidia-smi",
                &[
                    "--query-gpu=index,name,memory.total,memory.used,utilization.gpu".to_string(),
                    "--format=csv,noheader,nounits".to_string(),
                ],
                &std::collections::BTreeMap::new(),
            )
            .map_err(|e| VramError::Query(e.to_string()))?;

        if !output.success() {
            return Err(VramError::Query(output.stderr));
        }

        let mut statuses = Vec::new();
        for line in output.stdout.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let info = Self::parse_line(line)?;
            statuses.push(info);
        }

        Ok(statuses)
    }

    /// Parse a single line of nvidia-smi output.
    fn parse_line(line: &str) -> Result<VramInfo> {
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if parts.len() < 5 {
            return Err(VramError::Output);
        }

        let index = parts[0].parse().unwrap_or(0);
        let model = parts[1].to_string();
        let total_mib = parts[2].parse().unwrap_or(0);
        let used_mib = parts[3].parse().unwrap_or(0);
        let utilization = parts[4].split('%').next().unwrap_or("0").trim().parse().unwrap_or(0);

        Ok(VramInfo {
            index,
            model,
            total_mib,
            used_mib,
            free_mib: total_mib.saturating_sub(used_mib),
            utilization_percent: utilization,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{CommandError, CommandOutput, CommandRunner};
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    /// A mock command runner for testing.
    struct MockCommandRunner {
        responses: Arc<Mutex<Vec<CommandOutput>>>,
        call_count: Arc<Mutex<usize>>,
    }

    impl MockCommandRunner {
        fn new(responses: Vec<CommandOutput>) -> Self {
            Self {
                responses: Arc::new(Mutex::new(responses)),
                call_count: Arc::new(Mutex::new(0)),
            }
        }
    }

    impl CommandRunner for MockCommandRunner {
        fn run(&self, _program: &str, _args: &[String], _env: &BTreeMap<String, String>) -> std::result::Result<CommandOutput, CommandError> {
            let mut count = self.call_count.lock().unwrap();
            let response = if *count < self.responses.lock().unwrap().len() {
                let response = self.responses.lock().unwrap()[*count].clone();
                *count += 1;
                response
            } else {
                return Err(CommandError::Spawn {
                    program: "mock".to_string(),
                    reason: "no more responses".to_string(),
                });
            };
            Ok(response)
        }
    }

    fn csv_output(stdout: &str) -> CommandOutput {
        CommandOutput {
            stdout: stdout.to_string(),
            stderr: String::new(),
            status: Some(0),
        }
    }

    #[test]
    fn parse_single_gpu() {
        let output = csv_output("0, NVIDIA GeForce RTX 4090, 24576, 1024, 45");
        let info = VramManager::parse_line(output.stdout.lines().next().unwrap()).unwrap();
        assert_eq!(info.index, 0);
        assert_eq!(info.model, "NVIDIA GeForce RTX 4090");
        assert_eq!(info.total_mib, 24576);
        assert_eq!(info.used_mib, 1024);
        assert_eq!(info.free_mib, 23552);
        assert_eq!(info.utilization_percent, 45);
    }

    #[test]
    fn parse_multi_gpu() {
        let output = csv_output(
            "0, NVIDIA GeForce RTX 4090, 24576, 1024, 45\n1, NVIDIA GeForce RTX 4090, 24576, 2048, 55",
        );
        let lines: Vec<&str> = output.stdout.lines().collect();
        let info0 = VramManager::parse_line(lines[0]).unwrap();
        let info1 = VramManager::parse_line(lines[1]).unwrap();
        assert_eq!(info0.index, 0);
        assert_eq!(info1.index, 1);
        assert_eq!(info0.used_mib, 1024);
        assert_eq!(info1.used_mib, 2048);
    }

    #[test]
    fn query_with_mock() {
        let mock = MockCommandRunner::new(vec![csv_output("0, Test GPU, 8192, 2048, 30")]);
        let manager = VramManager::new(Box::new(mock));
        let info = manager.query(0).unwrap();
        assert_eq!(info.total_mib, 8192);
        assert_eq!(info.used_mib, 2048);
        assert_eq!(info.free_mib, 6144);
    }

    #[test]
    fn has_allocation() {
        let info = VramInfo {
            index: 0,
            model: "Test".to_string(),
            total_mib: 10000,
            used_mib: 1024,
            free_mib: 8976,
            utilization_percent: 25,
        };
        assert!(info.has_allocation());
        assert!(!info.is_idle());
    }

    #[test]
    fn is_idle_without_allocation() {
        let info = VramInfo {
            index: 0,
            model: "Test".to_string(),
            total_mib: 10000,
            used_mib: 0,
            free_mib: 10000,
            utilization_percent: 0,
        };
        assert!(!info.has_allocation());
        assert!(info.is_idle());
    }

    #[test]
    fn is_idle_with_low_utilization() {
        let info = VramInfo {
            index: 0,
            model: "Test".to_string(),
            total_mib: 10000,
            used_mib: 500,
            free_mib: 9500,
            utilization_percent: 5,
        };
        assert!(info.has_allocation());
        assert!(info.is_idle());
    }

    #[test]
    fn list_with_multiple_gpus() {
        let mock = MockCommandRunner::new(vec![csv_output(
            "0, GPU 0, 10000, 1024, 50\n1, GPU 1, 10000, 2048, 60",
        )]);
        let manager = VramManager::new(Box::new(mock));
        let infos = manager.list().unwrap();
        assert_eq!(infos.len(), 2);
        assert_eq!(infos[0].index, 0);
        assert_eq!(infos[1].index, 1);
    }

    #[test]
    fn query_with_no_status_output() {
        let mock = MockCommandRunner::new(vec![CommandOutput {
            stdout: String::new(),
            stderr: String::new(),
            status: Some(0),
        }]);
        let manager = VramManager::new(Box::new(mock));
        let result = manager.query(0);
        assert!(result.is_err());
    }

    #[test]
    fn query_with_nonexistent_gpu() {
        let mock = MockCommandRunner::new(vec![csv_output("0, Test GPU, 8192, 2048, 30")]);
        let manager = VramManager::new(Box::new(mock));
        let result = manager.query(99);
        assert!(result.is_err());
    }

    #[test]
    fn list_with_no_gpus() {
        let mock = MockCommandRunner::new(vec![csv_output("")]);
        let manager = VramManager::new(Box::new(mock));
        let result = manager.list();
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn query_with_failed_command() {
        let mock = MockCommandRunner::new(vec![CommandOutput {
            stdout: String::new(),
            stderr: "nvidia-smi: command not found".to_string(),
            status: Some(1),
        }]);
        let manager = VramManager::new(Box::new(mock));
        let result = manager.query(0);
        assert!(result.is_err());
    }

    #[test]
    fn list_with_failed_command() {
        let mock = MockCommandRunner::new(vec![CommandOutput {
            stdout: String::new(),
            stderr: "nvidia-smi: command not found".to_string(),
            status: Some(1),
        }]);
        let manager = VramManager::new(Box::new(mock));
        let result = manager.list();
        assert!(result.is_err());
    }
}