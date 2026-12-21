//! Btrfs snapshot orchestration.
//!
//! Manages Btrfs snapshots for data workspaces, providing atomic backups and
//! rollback capabilities. Snapshots are created before destructive operations
//! and can be rolled back if needed.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::error::{DomlyError, Result};
use crate::runner::CommandRunner;

/// Manages Btrfs snapshots for a data workspace.
pub struct SnapshotManager {
    runner: Box<dyn CommandRunner>,
    workspace_root: PathBuf,
}

/// A snapshot of a data workspace.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    /// The snapshot name.
    pub name: String,
    /// The snapshot path.
    pub path: String,
    /// The snapshot timestamp.
    pub timestamp: String,
}

impl SnapshotManager {
    /// Construct a manager that drives Btrfs through `runner`.
    pub fn new(runner: Box<dyn CommandRunner>, workspace_root: impl Into<PathBuf>) -> Self {
        SnapshotManager { runner, workspace_root: workspace_root.into() }
    }

    /// Create a snapshot of the workspace.
    pub fn create(&self, name: &str) -> Result<Snapshot> {
        let snapshot_path = self.workspace_root.join(".snapshots").join(name);

        // Create the snapshot directory.
        let output = self
            .runner
            .run("mkdir", &["-p".to_string(), snapshot_path.display().to_string()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("mkdir", "create snapshot dir", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("mkdir", "create snapshot dir", output.stderr));
        }

        // Create the Btrfs snapshot.
        let output = self
            .runner
            .run("btrfs", &["snapshot".to_string(), self.workspace_root.display().to_string(), snapshot_path.display().to_string()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("btrfs", "create snapshot", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("btrfs", "create snapshot", output.stderr));
        }

        Ok(Snapshot {
            name: name.to_string(),
            path: snapshot_path.display().to_string(),
            timestamp: "unknown".to_string(),
        })
    }

    /// List all snapshots.
    pub fn list(&self) -> Result<Vec<Snapshot>> {
        let snapshots_dir = self.workspace_root.join(".snapshots");

        // Check if snapshots directory exists.
        let output = self
            .runner
            .run("test", &["-d".to_string(), snapshots_dir.display().to_string()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("test", "check snapshots dir", e.to_string()))?;

        if !output.success() {
            return Ok(Vec::new());
        }

        // List snapshot directories.
        let output = self
            .runner
            .run("find", &["-maxdepth".to_string(), "1".to_string(), "-type".to_string(), "d".to_string(), snapshots_dir.display().to_string()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("find", "list snapshots", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("find", "list snapshots", output.stderr));
        }

        let mut snapshots = Vec::new();
        for line in output.stdout.lines() {
            let path = line.trim();
            if path.is_empty() {
                continue;
            }
            let name = path.rsplit('/').next().unwrap_or(path).to_string();
            snapshots.push(Snapshot {
                name: name.clone(),
                path: path.to_string(),
                timestamp: "unknown".to_string(),
            });
        }

        Ok(snapshots)
    }

    /// Delete a snapshot.
    pub fn delete(&self, name: &str) -> Result<()> {
        let snapshot_path = self.workspace_root.join(".snapshots").join(name);

        // Delete the Btrfs snapshot.
        let output = self
            .runner
            .run("btrfs", &["subvolume".to_string(), "delete".to_string(), snapshot_path.display().to_string()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("btrfs", "delete snapshot", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("btrfs", "delete snapshot", output.stderr));
        }

        Ok(())
    }

    /// Rollback the workspace to a previous snapshot.
    pub fn rollback(&self, name: &str) -> Result<()> {
        let snapshot_path = self.workspace_root.join(".snapshots").join(name);

        // Get the snapshot path.
        let output = self
            .runner
            .run("btrfs", &["subvolume".to_string(), "set-default".to_string(), snapshot_path.display().to_string()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("btrfs", "set default snapshot", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("btrfs", "set default snapshot", output.stderr));
        }

        Ok(())
    }
}