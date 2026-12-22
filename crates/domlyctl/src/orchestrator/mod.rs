//! System orchestration: GPU, Pod, AI, and system management.
//!
//! These modules wrap the external tools (nvidia-smi, podman, ai-supervisor)
//! behind testable interfaces. Each takes a [`CommandRunner`] so the
//! orchestration logic can be verified without the real tools.

pub mod gpu;
pub mod pod;
pub mod ai;
pub mod system;
pub mod data;
pub mod snapshot;
pub mod power;

pub use gpu::GpuManager;
pub use pod::PodManager;
pub use ai::AiManager;
pub use system::SystemHealth;
pub use data::DataWorkspace;
pub use snapshot::SnapshotManager;
pub use power::PowerManager;