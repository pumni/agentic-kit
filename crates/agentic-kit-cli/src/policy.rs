use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::spec::hex_sha256;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PolicySpec {
    pub version: u32,
    pub profiles: BTreeMap<String, CapabilityProfile>,
    #[serde(default)]
    pub threats: BTreeMap<String, Threat>,
    #[serde(default)]
    pub integrations: BTreeMap<String, Integration>,
    #[serde(default)]
    pub credentials: Vec<CredentialGrant>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CapabilityProfile {
    pub filesystem: FilesystemCapability,
    pub network: BinaryCapability,
    pub external_write: BinaryCapability,
    pub destructive_actions: DestructiveCapability,
    #[serde(default)]
    pub risk_acknowledgements: Vec<RiskAcknowledgement>,
    #[serde(default)]
    pub permission_bypass: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Integration {
    pub kind: IntegrationKind,
    pub source: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub external_write: bool,
    #[serde(default)]
    pub risk_acknowledged: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum IntegrationKind {
    Plugin,
    Hook,
    Mcp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CredentialGrant {
    pub id: String,
    pub environment: CredentialEnvironment,
    pub access: CredentialAccess,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum CredentialEnvironment {
    Development,
    Test,
    Staging,
    Production,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum CredentialAccess {
    Read,
    Write,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Threat {
    pub assets: Vec<String>,
    pub controls: Vec<ThreatControl>,
    pub tests: Vec<String>,
    pub owner: String,
    #[serde(default)]
    pub residual_risk: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ThreatControl {
    pub id: String,
    #[serde(default)]
    pub enforcement: Option<Enforcement>,
    #[serde(default = "default_true")]
    pub required: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Enforcement {
    NativePermission,
    Sandbox,
    Container,
    CredentialScope,
    ProtectedEnvironment,
    DeterministicHook,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum RiskAcknowledgement {
    FullFilesystem,
    NetworkAccess,
    ExternalWrite,
    DestructiveActions,
    PermissionBypass,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FilesystemCapability {
    ReadOnly,
    Workspace,
    Full,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum BinaryCapability {
    Deny,
    Allow,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DestructiveCapability {
    Deny,
    Approval,
    Allow,
}

fn default_true() -> bool {
    true
}

#[derive(Debug)]
pub struct LoadedPolicy {
    pub policy: PolicySpec,
    pub source_sha256: String,
}

pub fn load_policy(path: &Path) -> Result<LoadedPolicy, String> {
    let bytes = fs::read(path)
        .map_err(|error| format!("cannot read policy spec {}: {error}", path.display()))?;
    let policy: PolicySpec = serde_yaml_ng::from_slice(&bytes)
        .map_err(|error| format!("invalid policy spec {}: {error}", path.display()))?;
    validate_policy(&policy)?;
    Ok(LoadedPolicy {
        policy,
        source_sha256: hex_sha256(&bytes),
    })
}

pub fn validate_policy(policy: &PolicySpec) -> Result<(), String> {
    if policy.version != 1 {
        return Err(format!(
            "unsupported policy spec version {}; expected 1",
            policy.version
        ));
    }
    if policy.profiles.is_empty() {
        return Err("policy profiles must not be empty".into());
    }
    for id in policy.profiles.keys() {
        if !valid_id(id) {
            return Err(format!("invalid policy profile id {id:?}"));
        }
    }
    for (id, threat) in &policy.threats {
        if !valid_id(id) {
            return Err(format!("invalid threat id {id:?}"));
        }
        if threat.assets.is_empty() {
            return Err(format!("threat {id:?} must identify at least one asset"));
        }
        if threat.controls.is_empty() {
            return Err(format!("threat {id:?} must define at least one control"));
        }
        if threat.owner.trim().is_empty() {
            return Err(format!("threat {id:?} must define an owner"));
        }
        for control in &threat.controls {
            if !valid_id(&control.id) {
                return Err(format!(
                    "threat {id:?} has invalid control id {:?}",
                    control.id
                ));
            }
        }
    }
    for (id, integration) in &policy.integrations {
        if !valid_id(id) {
            return Err(format!("invalid integration id {id:?}"));
        }
        if integration.source.trim().is_empty() {
            return Err(format!("integration {id:?} must define a source"));
        }
    }
    for credential in &policy.credentials {
        if !valid_id(&credential.id) {
            return Err(format!("invalid credential id {:?}", credential.id));
        }
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_profiles() {
        assert!(
            validate_policy(&PolicySpec {
                version: 1,
                profiles: BTreeMap::new(),
                threats: BTreeMap::new(),
                integrations: BTreeMap::new(),
                credentials: Vec::new(),
            })
            .is_err()
        );
    }
}
