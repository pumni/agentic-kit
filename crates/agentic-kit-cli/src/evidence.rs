use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceBundle {
    pub schema_version: u32,
    pub task_id: String,
    pub repository: RepositoryEvidence,
    pub environment: EnvironmentEvidence,
    pub config_sha256: String,
    pub policy_sha256: String,
    pub checks: Vec<CheckEvidence>,
    pub result: BundleResult,
    pub claims: Claims,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryEvidence {
    pub head: String,
    pub base: Option<String>,
    pub diff_sha256: String,
    pub dirty: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentEvidence {
    pub os: String,
    pub arch: String,
    pub agent_harness: Option<String>,
    pub harness_version: Option<String>,
    pub kit_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CheckEvidence {
    pub id: String,
    pub argv: Vec<String>,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub stdout: String,
    pub stderr: String,
    pub result: CheckResult,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckResult {
    Passed,
    Failed,
    TimedOut,
    Cancelled,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BundleResult {
    Passed,
    Failed,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Claims {
    pub assumptions: Vec<String>,
    pub unverified: Vec<String>,
    pub residual_risk: Vec<String>,
}

pub fn write_bundle(path: &Path, bundle: &EvidenceBundle) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(bundle)
        .map_err(|error| format!("cannot serialize evidence: {error}"))?;
    fs::write(path, bytes)
        .map_err(|error| format!("cannot write evidence {}: {error}", path.display()))
}

pub fn read_bundle(path: &Path) -> Result<EvidenceBundle, String> {
    let bytes = fs::read(path)
        .map_err(|error| format!("cannot read evidence {}: {error}", path.display()))?;
    serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid evidence {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_serialization_is_deterministic() {
        let bundle = EvidenceBundle {
            schema_version: 1,
            task_id: "AUTH-142".into(),
            repository: RepositoryEvidence {
                head: "abc".into(),
                base: None,
                diff_sha256: "0".repeat(64),
                dirty: true,
            },
            environment: EnvironmentEvidence {
                os: "test".into(),
                arch: "test".into(),
                agent_harness: None,
                harness_version: None,
                kit_version: "test".into(),
            },
            config_sha256: "1".repeat(64),
            policy_sha256: "2".repeat(64),
            checks: vec![],
            result: BundleResult::Passed,
            claims: Claims::default(),
        };
        assert_eq!(
            serde_json::to_vec_pretty(&bundle).unwrap(),
            serde_json::to_vec_pretty(&bundle).unwrap()
        );
    }
}
