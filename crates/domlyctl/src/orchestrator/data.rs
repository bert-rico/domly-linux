//! Data workspace scaffolding.
//!
//! `domlyctl data init` scaffolds a data workspace: a locked `pyproject.toml`
//! (uv + polars + duckdb + marimo), a `.sops.yaml` template, and a local
//! marimo-pair + HTTP MCP configuration.

use std::path::Path;

use crate::error::{DomlyError, Result};

/// Scaffolds a data workspace.
#[derive(Debug)]
pub struct DataWorkspace {
    root: std::path::PathBuf,
}

impl DataWorkspace {
    /// Construct a workspace rooted at `root`.
    pub fn new(root: impl Into<std::path::PathBuf>) -> Self {
        DataWorkspace { root: root.into() }
    }

    /// Initialize the data workspace.
    pub fn init(&self) -> Result<()> {
        // Create the directory structure.
        std::fs::create_dir_all(&self.root).map_err(|e| DomlyError::io(format!("cannot create workspace dir: {e}")))?;

        // Write pyproject.toml.
        let pyproject = r#"[project]
name = "data-workspace"
version = "0.1.0"
requires-python = ">=3.11"
dependencies = [
    "polars>=1.0",
    "duckdb>=1.0",
    "marimo>=0.1",
]

[tool.uv]
# Lock dependencies for reproducibility.
"#;
        std::fs::write(self.root.join("pyproject.toml"), pyproject)
            .map_err(|e| DomlyError::io(format!("cannot write pyproject.toml: {e}")))?;

        // Write .sops.yaml template.
        let sops_template = r#"# SOPS configuration for this data workspace.
creation_rules:
  - path_regex: .*\.enc\.yaml
    age: >-
      REPLACE_WITH_YOUR_AGE_PUBLIC_KEY
"#;
        std::fs::write(self.root.join(".sops.yaml"), sops_template)
            .map_err(|e| DomlyError::io(format!("cannot write .sops.yaml: {e}")))?;

        // Write marimo-pair + HTTP MCP configuration.
        let mcp_config = r#"{
  "mcpServers": {
    "data-workspace": {
      "command": "marimo-pair",
      "args": ["--transport", "http", "--port", "8080"]
    }
  }
}
"#;
        std::fs::write(self.root.join(".mcp.json"), mcp_config)
            .map_err(|e| DomlyError::io(format!("cannot write .mcp.json: {e}")))?;

        Ok(())
    }

    /// The root of the workspace.
    pub fn root(&self) -> &Path {
        &self.root
    }
}