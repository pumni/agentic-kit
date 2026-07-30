use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProjectSpec {
    pub version: u32,
    pub project: Project,
    pub checks: BTreeMap<String, Check>,
    pub profiles: BTreeMap<String, Profile>,
    #[serde(default)]
    pub adapters: BTreeMap<String, AdapterSelection>,
    #[serde(default)]
    pub packs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdapterSelection {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_policy_profile")]
    pub policy_profile: String,
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default)]
    pub experimental: bool,
}

fn default_true() -> bool {
    true
}

fn default_policy_profile() -> String {
    "local-coding".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub instructions: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub argv: Vec<String>,
    #[serde(default)]
    pub required: bool,
    pub timeout: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub checks: Vec<String>,
    #[serde(default)]
    pub require_clean_exit: bool,
}

#[derive(Debug)]
pub struct LoadedSpec {
    pub spec: ProjectSpec,
    pub source_sha256: String,
}

pub fn load_project(path: &Path) -> Result<LoadedSpec, String> {
    let bytes = fs::read(path)
        .map_err(|error| format!("cannot read project spec {}: {error}", path.display()))?;
    let spec: ProjectSpec = serde_yaml_ng::from_slice(&bytes)
        .map_err(|error| format!("invalid project spec {}: {error}", path.display()))?;
    validate_project(&spec)?;

    Ok(LoadedSpec {
        spec,
        source_sha256: hex_sha256(&bytes),
    })
}

pub fn validate_project(spec: &ProjectSpec) -> Result<(), String> {
    if spec.version != 1 {
        return Err(format!(
            "unsupported project spec version {}; expected 1",
            spec.version
        ));
    }
    if spec.project.name.trim().is_empty() {
        return Err("project.name must not be empty".into());
    }
    if spec.project.instructions.trim().is_empty() {
        return Err("project.instructions must not be empty".into());
    }
    if spec.checks.is_empty() {
        return Err("checks must contain at least one check".into());
    }
    if spec.profiles.is_empty() {
        return Err("profiles must contain at least one profile".into());
    }
    let mut packs = BTreeSet::new();
    for pack in &spec.packs {
        if pack != "database-migration" {
            return Err(format!("unknown optional pack {pack:?}"));
        }
        if !packs.insert(pack) {
            return Err(format!("duplicate optional pack {pack:?}"));
        }
    }

    for (id, check) in &spec.checks {
        validate_id("check", id)?;
        if check.argv.is_empty() || check.argv[0].trim().is_empty() {
            return Err(format!("check {id:?} must have a non-empty argv"));
        }
        if check.argv.iter().any(|argument| argument.contains('\0')) {
            return Err(format!("check {id:?} argv contains a NUL byte"));
        }
        parse_duration(&check.timeout)
            .map_err(|error| format!("check {id:?} has invalid timeout: {error}"))?;
    }

    for (id, profile) in &spec.profiles {
        validate_id("profile", id)?;
        if profile.checks.is_empty() {
            return Err(format!("profile {id:?} must contain at least one check"));
        }
        let mut seen = BTreeSet::new();
        for check_id in &profile.checks {
            if !spec.checks.contains_key(check_id) {
                return Err(format!(
                    "profile {id:?} references unknown check {check_id:?}"
                ));
            }
            if !seen.insert(check_id) {
                return Err(format!(
                    "profile {id:?} contains duplicate check {check_id:?}"
                ));
            }
        }
    }

    for (id, adapter) in &spec.adapters {
        validate_id("adapter", id)?;
        if adapter.policy_profile.trim().is_empty() {
            return Err(format!("adapter {id:?} policy_profile must not be empty"));
        }
    }

    Ok(())
}

fn validate_id(kind: &str, id: &str) -> Result<(), String> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(format!(
            "{kind} id {id:?} must contain only lowercase ASCII letters, digits, and hyphens"
        ));
    }
    Ok(())
}

pub fn parse_duration(value: &str) -> Result<Duration, String> {
    if value.len() < 2 {
        return Err("expected a positive duration such as 30s, 5m, or 1h".into());
    }
    let (number, unit) = value.split_at(value.len() - 1);
    let amount: u64 = number
        .parse()
        .map_err(|_| "duration amount must be a positive integer".to_string())?;
    if amount == 0 {
        return Err("duration must be greater than zero".into());
    }
    let seconds = match unit {
        "s" => amount,
        "m" => amount
            .checked_mul(60)
            .ok_or_else(|| "duration is too large".to_string())?,
        "h" => amount
            .checked_mul(3600)
            .ok_or_else(|| "duration is too large".to_string())?,
        _ => return Err("duration unit must be s, m, or h".into()),
    };
    Ok(Duration::from_secs(seconds))
}

pub fn hex_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut encoded = String::with_capacity(digest.len() * 2);
    for byte in digest {
        write!(&mut encoded, "{byte:02x}").expect("writing to a string cannot fail");
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_spec() -> ProjectSpec {
        ProjectSpec {
            version: 1,
            project: Project {
                name: "example".into(),
                instructions: "AGENTS.md".into(),
            },
            checks: BTreeMap::from([(
                "unit".into(),
                Check {
                    argv: vec!["cargo".into(), "test".into()],
                    required: true,
                    timeout: "5m".into(),
                },
            )]),
            profiles: BTreeMap::from([(
                "handoff".into(),
                Profile {
                    checks: vec!["unit".into()],
                    require_clean_exit: true,
                },
            )]),
            adapters: BTreeMap::new(),
            packs: Vec::new(),
        }
    }

    #[test]
    fn accepts_valid_project() {
        assert_eq!(validate_project(&valid_spec()), Ok(()));
    }

    #[test]
    fn rejects_unknown_profile_check() {
        let mut spec = valid_spec();
        spec.profiles
            .get_mut("handoff")
            .unwrap()
            .checks
            .push("missing".into());
        assert!(
            validate_project(&spec)
                .unwrap_err()
                .contains("unknown check")
        );
    }

    #[test]
    fn rejects_empty_argv() {
        let mut spec = valid_spec();
        spec.checks.get_mut("unit").unwrap().argv.clear();
        assert!(
            validate_project(&spec)
                .unwrap_err()
                .contains("non-empty argv")
        );
    }

    #[test]
    fn parses_supported_durations() {
        assert_eq!(parse_duration("30s").unwrap(), Duration::from_secs(30));
        assert_eq!(parse_duration("5m").unwrap(), Duration::from_secs(300));
        assert_eq!(parse_duration("1h").unwrap(), Duration::from_secs(3600));
        assert!(parse_duration("0s").is_err());
        assert!(parse_duration("10ms").is_err());
    }
}
