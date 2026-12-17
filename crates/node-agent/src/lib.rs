//! Safe local preflight and capability reporting for community provider nodes.
//!
//! This crate does not execute tenant workloads and does not expose host commands.
//! Network registration is intentionally not implemented until the control plane
//! provides durable node identity, authentication, revocation, and quotas.

use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeArchitecture {
    X86_64,
    Aarch64,
    Unsupported,
}

impl NodeArchitecture {
    pub fn current() -> Self {
        match std::env::consts::ARCH {
            "x86_64" => Self::X86_64,
            "aarch64" => Self::Aarch64,
            _ => Self::Unsupported,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NodeResources {
    pub logical_cpus: u16,
    pub memory_total_mb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NodeCapabilities {
    pub agent_version: String,
    pub operating_system: String,
    pub architecture: NodeArchitecture,
    pub resources: NodeResources,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProviderConfig {
    pub control_plane_url: String,
    pub node_name: String,
    pub max_cpu: u16,
    pub max_memory_mb: u64,
    pub accept_workloads: bool,
}

impl ProviderConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        let url = self.control_plane_url.trim();
        let secure_remote = url.starts_with("https://");
        let local_http = url.strip_prefix("http://").is_some_and(|rest| {
            let authority = rest.split('/').next().unwrap_or_default();
            let host = authority.split(':').next().unwrap_or_default();
            host == "localhost" || host == "127.0.0.1"
        });
        if !(secure_remote || local_http) {
            return Err(ConfigError::InsecureControlPlane);
        }
        if self.node_name.trim().is_empty() || self.node_name.len() > 64 {
            return Err(ConfigError::InvalidNodeName);
        }
        if self.max_cpu == 0 || self.max_memory_mb < 128 {
            return Err(ConfigError::InvalidResourceLimit);
        }
        Ok(())
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("control plane must use HTTPS (HTTP is allowed only for localhost testing)")]
    InsecureControlPlane,
    #[error("node name must contain 1-64 characters")]
    InvalidNodeName,
    #[error("resource limits must request at least one CPU and 128 MiB memory")]
    InvalidResourceLimit,
    #[error("configuration file could not be read or parsed")]
    InvalidConfig,
}

pub fn detect_capabilities() -> NodeCapabilities {
    let logical_cpus = std::thread::available_parallelism()
        .map(|n| n.get().min(u16::MAX as usize) as u16)
        .unwrap_or(1);

    NodeCapabilities {
        agent_version: env!("CARGO_PKG_VERSION").to_owned(),
        operating_system: std::env::consts::OS.to_owned(),
        architecture: NodeArchitecture::current(),
        resources: NodeResources {
            logical_cpus,
            memory_total_mb: detect_memory_mb(),
        },
    }
}

fn detect_memory_mb() -> u64 {
    let contents = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    contents.lines()
        .find_map(|line| {
            let value = line.strip_prefix("MemTotal:")?.split_whitespace().next()?;
            value.parse::<u64>().ok().map(|kb| kb / 1024)
        })
        .unwrap_or(0)
}

pub fn load_config(path: &Path) -> Result<ProviderConfig, ConfigError> {
    let contents = fs::read_to_string(path).map_err(|_| ConfigError::InvalidConfig)?;
    let config: ProviderConfig =
        serde_json::from_str(&contents).map_err(|_| ConfigError::InvalidConfig)?;
    config.validate()?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ProviderConfig {
        ProviderConfig {
            control_plane_url: "https://cloud.example.test".into(),
            node_name: "community-node".into(),
            max_cpu: 2,
            max_memory_mb: 1024,
            accept_workloads: false,
        }
    }

    #[test]
    fn rejects_plain_http_remote_control_plane() {
        let mut value = config();
        value.control_plane_url = "http://cloud.example.test".into();
        assert_eq!(value.validate(), Err(ConfigError::InsecureControlPlane));
    }

    #[test]
    fn allows_localhost_http_for_development() {
        let mut value = config();
        value.control_plane_url = "http://127.0.0.1:8787".into();
        assert!(value.validate().is_ok());
    }

    #[test]
    fn rejects_lookalike_localhost_domain() {
        let mut value = config();
        value.control_plane_url = "http://localhost.attacker.invalid".into();
        assert_eq!(value.validate(), Err(ConfigError::InsecureControlPlane));
    }

    #[test]
    fn rejects_empty_node_name() {
        let mut value = config();
        value.node_name = " ".into();
        assert_eq!(value.validate(), Err(ConfigError::InvalidNodeName));
    }

    #[test]
    fn detects_supported_architecture() {
        assert_ne!(NodeArchitecture::current(), NodeArchitecture::Unsupported);
    }
}
