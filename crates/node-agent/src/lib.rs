//! Safe provider identity, preflight, and control-plane enrollment.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ed25519_dalek::{Signer, SigningKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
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
        let secure_remote = url.strip_prefix("https://").is_some_and(valid_authority);
        let local_http = url.strip_prefix("http://").is_some_and(|rest| {
            let authority = rest.split('/').next().unwrap_or_default();
            let host = authority.split(':').next().unwrap_or_default();
            (host == "localhost" || host == "127.0.0.1") && valid_authority(authority)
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

fn valid_authority(rest: &str) -> bool {
    let authority = rest.split('/').next().unwrap_or_default();
    !authority.is_empty()
        && !authority.contains('@')
        && !authority.starts_with('.')
        && !authority.ends_with('.')
        && !authority.contains(' ')
        && !authority.contains('\\')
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

#[derive(Debug, Error)]
pub enum IdentityError {
    #[error("identity already exists; refusing to overwrite it")]
    AlreadyExists,
    #[error("could not create or secure identity file")]
    Storage,
    #[error("identity file is invalid or has an unsupported format")]
    Invalid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeIdentity {
    pub format_version: u8,
    pub public_key_hex: String,
    secret_key_hex: String,
}

impl NodeIdentity {
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        Self {
            format_version: 1,
            public_key_hex: hex::encode(signing_key.verifying_key().to_bytes()),
            secret_key_hex: hex::encode(signing_key.to_bytes()),
        }
    }

    pub fn sign_challenge(&self, challenge: &[u8]) -> Result<String, IdentityError> {
        if self.format_version != 1 {
            return Err(IdentityError::Invalid);
        }
        let secret = hex::decode(&self.secret_key_hex).map_err(|_| IdentityError::Invalid)?;
        let secret: [u8; 32] = secret.try_into().map_err(|_| IdentityError::Invalid)?;
        let signing_key = SigningKey::from_bytes(&secret);
        if hex::encode(signing_key.verifying_key().to_bytes()) != self.public_key_hex {
            return Err(IdentityError::Invalid);
        }
        Ok(hex::encode(signing_key.sign(challenge).to_bytes()))
    }

    pub fn load(path: &Path) -> Result<Self, IdentityError> {
        let contents = fs::read_to_string(path).map_err(|_| IdentityError::Storage)?;
        let identity: Self = serde_json::from_str(&contents).map_err(|_| IdentityError::Invalid)?;
        if identity.format_version != 1 || identity.public_key_hex.len() != 64 {
            return Err(IdentityError::Invalid);
        }
        Ok(identity)
    }

    pub fn save_new(&self, path: &Path) -> Result<(), IdentityError> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|_| IdentityError::Storage)?;
        write_private_new(path, &bytes)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeCredentials {
    pub control_plane_url: String,
    pub node_id: String,
    pub node_token: String,
}

impl NodeCredentials {
    pub fn save_new(&self, path: &Path) -> Result<(), IdentityError> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|_| IdentityError::Storage)?;
        write_private_new(path, &bytes)
    }

    pub fn load(path: &Path) -> Result<Self, IdentityError> {
        let contents = fs::read_to_string(path).map_err(|_| IdentityError::Storage)?;
        let credentials: Self =
            serde_json::from_str(&contents).map_err(|_| IdentityError::Invalid)?;
        if credentials.node_token.len() != 43
            || !credentials
                .node_token
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
        {
            return Err(IdentityError::Invalid);
        }
        Ok(credentials)
    }

    fn replace(&self, path: &Path) -> Result<(), IdentityError> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|_| IdentityError::Storage)?;
        write_private_replace(path, &bytes)
    }
}

fn write_private_new(path: &Path, bytes: &[u8]) -> Result<(), IdentityError> {
    if path.exists() {
        return Err(IdentityError::AlreadyExists);
    }
    let parent = path.parent().ok_or(IdentityError::Storage)?;
    fs::create_dir_all(parent).map_err(|_| IdentityError::Storage)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))
            .map_err(|_| IdentityError::Storage)?;
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            IdentityError::AlreadyExists
        } else {
            IdentityError::Storage
        }
    })?;
    file.write_all(bytes).map_err(|_| IdentityError::Storage)?;
    file.sync_all().map_err(|_| IdentityError::Storage)?;
    Ok(())
}

pub fn default_config_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    #[cfg(not(windows))]
    let base = std::env::var_os("HOME").map(PathBuf::from)?.join(".config");
    Some(base.join("nelroot-cloud"))
}

pub fn default_identity_path() -> Option<PathBuf> {
    Some(default_config_dir()?.join("node-identity.json"))
}

pub fn default_credentials_path() -> Option<PathBuf> {
    Some(default_config_dir()?.join("node-credentials.json"))
}

pub fn detect_capabilities() -> NodeCapabilities {
    let logical_cpus = std::thread::available_parallelism()
        .map(|count| count.get().min(u16::MAX as usize) as u16)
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
    fs::read_to_string("/proc/meminfo")
        .unwrap_or_default()
        .lines()
        .find_map(|line| {
            let value = line.strip_prefix("MemTotal:")?.split_whitespace().next()?;
            value.parse::<u64>().ok().map(|kb| kb / 1024)
        })
        .unwrap_or(0)
}

pub fn enroll(
    control_plane_url: &str,
    node_name: &str,
    identity_path: &Path,
    credentials_path: &Path,
    provider_kind: &str,
    organization_name: Option<&str>,
    region: Option<&str>,
) -> Result<NodeCredentials, AgentError> {
    if credentials_path.exists() {
        return Err(IdentityError::AlreadyExists.into());
    }
    let base = control_plane_url.trim().trim_end_matches('/');
    let config = ProviderConfig {
        control_plane_url: base.to_owned(),
        node_name: node_name.to_owned(),
        max_cpu: 1,
        max_memory_mb: 512,
        accept_workloads: false,
    };
    config.validate()?;
    let identity = NodeIdentity::load(identity_path)?;
    let client = reqwest::blocking::Client::builder()
        .https_only(base.starts_with("https://"))
        .timeout(std::time::Duration::from_secs(15))
        .build()?;

    let challenge_response: ChallengeResponse = client
        .post(format!("{base}/v1/nodes/enrollment-challenges"))
        .json(&serde_json::json!({ "public_key_hex": identity.public_key_hex }))
        .send()?
        .error_for_status()?
        .json()?;
    let challenge = URL_SAFE_NO_PAD.decode(&challenge_response.challenge)?;
    if challenge.len() != 32 {
        return Err(AgentError::InvalidServerResponse);
    }
    let signature_hex = identity.sign_challenge(&challenge)?;
    let capabilities = detect_capabilities();
    let response: EnrollmentResponse = client
        .post(format!("{base}/v1/nodes/register"))
        .json(&serde_json::json!({
            "challenge_id": challenge_response.challenge_id,
            "public_key_hex": identity.public_key_hex,
            "signature_hex": signature_hex,
            "name": node_name,
            "provider_kind": provider_kind,
            "organization_name": organization_name,
            "region": region,
            "capabilities": capabilities,
        }))
        .send()?
        .error_for_status()?
        .json()?;

    let credentials = NodeCredentials {
        control_plane_url: base.to_owned(),
        node_id: response.node_id,
        node_token: response.node_token,
    };
    credentials.save_new(credentials_path)?;
    Ok(credentials)
}

pub fn heartbeat(credentials_path: &Path) -> Result<String, AgentError> {
    let credentials = NodeCredentials::load(credentials_path)?;
    let base = credentials.control_plane_url.trim_end_matches('/');
    let client = reqwest::blocking::Client::builder()
        .https_only(base.starts_with("https://"))
        .timeout(std::time::Duration::from_secs(15))
        .build()?;
    let response: HeartbeatResponse = client
        .post(format!("{base}/v1/nodes/heartbeat"))
        .bearer_auth(&credentials.node_token)
        .send()?
        .error_for_status()?
        .json()?;
    Ok(response.status)
}

#[derive(Debug, Deserialize)]
struct ChallengeResponse {
    challenge_id: String,
    challenge: String,
}

#[derive(Debug, Deserialize)]
struct EnrollmentResponse {
    node_id: String,
    node_token: String,
}

#[derive(Debug, Deserialize)]
struct HeartbeatResponse {
    status: String,
}

#[derive(Debug, Error)]
pub enum AgentError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Identity(#[from] IdentityError),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Base64(#[from] base64::DecodeError),
    #[error("control plane returned an invalid response")]
    InvalidServerResponse,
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
    fn rejects_https_without_host() {
        let mut value = config();
        value.control_plane_url = "https:///path".into();
        assert_eq!(value.validate(), Err(ConfigError::InsecureControlPlane));
    }

    #[test]
    fn detects_supported_architecture() {
        assert_ne!(NodeArchitecture::current(), NodeArchitecture::Unsupported);
    }

    #[test]
    fn generated_identity_has_ed25519_public_key() {
        let identity = NodeIdentity::generate();
        assert_eq!(identity.public_key_hex.len(), 64);
        assert_eq!(identity.format_version, 1);
    }

    #[test]
    fn generated_identity_signs_a_challenge() {
        let identity = NodeIdentity::generate();
        let signature = identity.sign_challenge(b"test-challenge").unwrap();
        assert_eq!(signature.len(), 128);
    }
}

#[derive(Debug, Deserialize)]
struct RotatedCredentialsResponse {
    node_id: String,
    node_token: String,
}

#[derive(Debug, Deserialize)]
struct RevokedResponse {
    status: String,
}

fn control_plane_client(base: &str) -> Result<reqwest::blocking::Client, AgentError> {
    let config = ProviderConfig {
        control_plane_url: base.to_owned(),
        node_name: "credential-operation".to_owned(),
        max_cpu: 1,
        max_memory_mb: 128,
        accept_workloads: false,
    };
    config.validate()?;
    Ok(reqwest::blocking::Client::builder()
        .https_only(base.starts_with("https://"))
        .timeout(std::time::Duration::from_secs(15))
        .build()?)
}

pub fn rotate_credentials(credentials_path: &Path) -> Result<String, AgentError> {
    let mut credentials = NodeCredentials::load(credentials_path)?;
    let base = credentials.control_plane_url.trim_end_matches('/');
    let client = control_plane_client(base)?;
    let response: RotatedCredentialsResponse = client
        .post(format!("{base}/v1/nodes/credentials/rotate"))
        .bearer_auth(&credentials.node_token)
        .send()?
        .error_for_status()?
        .json()?;
    if response.node_id != credentials.node_id
        || response.node_token.len() != 43
        || !response
            .node_token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(AgentError::InvalidServerResponse);
    }
    credentials.node_token = response.node_token;
    credentials.replace(credentials_path)?;
    Ok(credentials.node_id)
}

pub fn revoke_credentials(credentials_path: &Path) -> Result<String, AgentError> {
    let credentials = NodeCredentials::load(credentials_path)?;
    let base = credentials.control_plane_url.trim_end_matches('/');
    let client = control_plane_client(base)?;
    let response: RevokedResponse = client
        .post(format!("{base}/v1/nodes/revoke"))
        .bearer_auth(&credentials.node_token)
        .send()?
        .error_for_status()?
        .json()?;
    if response.status != "revoked" {
        return Err(AgentError::InvalidServerResponse);
    }
    fs::remove_file(credentials_path).map_err(|_| IdentityError::Storage)?;
    Ok(credentials.node_id)
}

fn write_private_replace(path: &Path, bytes: &[u8]) -> Result<(), IdentityError> {
    let parent = path.parent().ok_or(IdentityError::Storage)?;
    let file_name = path.file_name().ok_or(IdentityError::Storage)?;
    let temporary = parent.join(format!(
        ".{}.{}.tmp",
        file_name.to_string_lossy(),
        std::process::id()
    ));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&temporary)
        .map_err(|_| IdentityError::Storage)?;
    if file.write_all(bytes).is_err() || file.sync_all().is_err() {
        let _ = fs::remove_file(&temporary);
        return Err(IdentityError::Storage);
    }
    drop(file);
    if fs::rename(&temporary, path).is_err() {
        let _ = fs::remove_file(&temporary);
        return Err(IdentityError::Storage);
    }
    Ok(())
}
