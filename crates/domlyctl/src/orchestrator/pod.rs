//! Disposable Podman lakehouse pods.
//!
//! `domlyctl pod up` / `down` / `list` manage disposable local pods
//! (postgres-pgvector, s3-minio, iceberg-rest-catalog) through the
//! [`CommandRunner`]. All pod services are loopback-only by default.

use std::collections::BTreeMap;

use crate::error::{DomlyError, Result};
use crate::runner::CommandRunner;

/// A known lakehouse template and its container image + exposed ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// The template name (used as the pod name).
    pub name: &'static str,
    /// The container image to run.
    pub image: &'static str,
    /// The host ports the template exposes.
    pub ports: &'static [u32],
}

/// The built-in lakehouse templates.
pub const TEMPLATES: &[Template] = &[
    Template { name: "postgres-pgvector", image: "docker.io/library/postgres:16", ports: &[5432] },
    Template { name: "s3-minio", image: "docker.io/minio/minio:latest", ports: &[9000] },
    Template { name: "iceberg-rest-catalog", image: "docker.io/apache/iceberg-rest-catalog:latest", ports: &[8181] },
];

/// Manages Podman lakehouse pods.
pub struct PodManager {
    runner: Box<dyn CommandRunner>,
}

/// A running pod's status.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PodStatus {
    /// The pod name.
    pub name: String,
    /// Whether the pod is running.
    pub running: bool,
    /// The ports exposed by the pod.
    pub ports: Vec<u32>,
}

impl PodManager {
    /// Construct a manager that drives Podman through `runner`.
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        PodManager { runner }
    }

    /// Launch a pod for the given template.
    pub fn up(&self, template: &str) -> Result<PodStatus> {
        let template = self.resolve_template(template)?;

        let mut args: Vec<String> = vec!["run".into(), "-d".into(), "--replace".into(), "--name".into(), template.name.into()];
        for port in template.ports {
            args.push("-p".into());
            args.push(format!("127.0.0.1:{port}:{port}"));
        }
        args.push(template.image.into());

        let output = self.runner.run("podman", &args, &BTreeMap::new()).map_err(|e| DomlyError::external("podman", "run", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::PodLifecycle { name: template.name.into(), action: "run".to_string(), reason: output.stderr });
        }

        Ok(PodStatus { name: template.name.into(), running: true, ports: template.ports.to_vec() })
    }

    /// Stop the pod with the given name.
    pub fn down(&self, name: &str) -> Result<()> {
        let output = self
            .runner
            .run("podman", &["stop".into(), "-t".into(), "15".into(), name.into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("podman", "stop", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::PodLifecycle { name: name.to_string(), action: "stop".to_string(), reason: output.stderr });
        }

        Ok(())
    }

    /// List running pods (by checking podman ps output).
    pub fn list(&self) -> Result<Vec<PodStatus>> {
        let output = self
            .runner
            .run("podman", &["ps".into(), "--format".into(), "{{.Names}}".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("podman", "ps", e.to_string()))?;

        if !output.success() {
            return Err(DomlyError::external("podman", "ps", output.stderr));
        }

        let mut pods = Vec::new();
        for line in output.stdout.lines() {
            let name = line.trim();
            if name.is_empty() {
                continue;
            }
            pods.push(PodStatus { name: name.to_string(), running: true, ports: vec![] });
        }

        Ok(pods)
    }

    /// Resolve a template name to its template definition.
    fn resolve_template(&self, name: &str) -> Result<&'static Template> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DomlyError::TemplateFieldMissing { name: "empty".into(), fields: "template name".into() });
        }
        TEMPLATES
            .iter()
            .find(|template| template.name == name)
            .ok_or_else(|| DomlyError::TemplateFieldMissing { name: name.into(), fields: "template not found".into() })
    }
}