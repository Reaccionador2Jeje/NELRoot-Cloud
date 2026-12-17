//! Shared control-plane types. This crate does not execute tenant workloads.
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

pub const API_VERSION: &str = "v1";
pub const MAX_CPU: u8 = 1;
pub const MAX_MEMORY_MB: u32 = 512;
pub const MAX_STORAGE_MB: u32 = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Architecture {
    X86_64,
    Aarch64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellStatus {
    Queued,
    Provisioning,
    Running,
    Suspended,
    Interrupted,
    Failed,
    Deleting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceStatus {
    Local,
    Syncing,
    Persistent,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResourceLimits {
    pub cpu: u8,
    pub memory_mb: u32,
    pub storage_mb: u32,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            cpu: 1,
            memory_mb: 512,
            storage_mb: 2048,
        }
    }
}

impl ResourceLimits {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.cpu == 0 || self.cpu > MAX_CPU {
            return Err(ValidationError::CpuOutOfRange);
        }
        if !(128..=MAX_MEMORY_MB).contains(&self.memory_mb) {
            return Err(ValidationError::MemoryOutOfRange);
        }
        if self.storage_mb == 0 || self.storage_mb > MAX_STORAGE_MB {
            return Err(ValidationError::StorageOutOfRange);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateShellRequest {
    pub name: String,
    pub image: String,
    pub architecture: Architecture,
    #[serde(default)]
    pub resources: ResourceLimits,
}

impl CreateShellRequest {
    pub fn validate(&self) -> Result<(), ValidationError> {
        let name = self.name.trim();
        if name.is_empty()
            || name.len() > 48
            || !name
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
        {
            return Err(ValidationError::InvalidName);
        }
        if self.image.trim().is_empty() || self.image.len() > 128 {
            return Err(ValidationError::InvalidImage);
        }
        self.resources.validate()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Shell {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub name: String,
    pub image: String,
    pub architecture: Architecture,
    pub status: ShellStatus,
    pub workspace_status: WorkspaceStatus,
    pub resources: ResourceLimits,
}

impl Shell {
    pub fn queued(owner_id: Uuid, request: CreateShellRequest) -> Result<Self, ValidationError> {
        request.validate()?;
        Ok(Self {
            id: Uuid::new_v4(),
            owner_id,
            name: request.name.trim().to_owned(),
            image: request.image,
            architecture: request.architecture,
            status: ShellStatus::Queued,
            workspace_status: WorkspaceStatus::Local,
            resources: request.resources,
        })
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("shell name must be 1-48 ASCII letters, digits, '-' or '_'")]
    InvalidName,
    #[error("image reference must contain 1-128 characters")]
    InvalidImage,
    #[error("CPU request exceeds the per-shell limit")]
    CpuOutOfRange,
    #[error("memory must be between 128 and 512 MiB")]
    MemoryOutOfRange,
    #[error("storage must be between 1 and 2048 MiB")]
    StorageOutOfRange,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> CreateShellRequest {
        CreateShellRequest {
            name: "dev-shell".into(),
            image: "debian:13".into(),
            architecture: Architecture::X86_64,
            resources: ResourceLimits::default(),
        }
    }

    #[test]
    fn new_shell_is_queued_not_falsely_running() {
        let shell = Shell::queued(Uuid::new_v4(), request()).unwrap();
        assert_eq!(shell.status, ShellStatus::Queued);
        assert_eq!(shell.workspace_status, WorkspaceStatus::Local);
    }

    #[test]
    fn rejects_path_traversal_in_names() {
        let mut input = request();
        input.name = "../host".into();
        assert_eq!(input.validate(), Err(ValidationError::InvalidName));
    }

    #[test]
    fn rejects_excessive_memory() {
        let mut input = request();
        input.resources.memory_mb = 4096;
        assert_eq!(input.validate(), Err(ValidationError::MemoryOutOfRange));
    }

    #[test]
    fn architecture_has_stable_json_name() {
        assert_eq!(
            serde_json::to_string(&Architecture::Aarch64).unwrap(),
            "\"aarch64\""
        );
    }
}
