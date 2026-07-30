use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::policy::PolicySpec;
use crate::spec::{ProjectSpec, hex_sha256};

pub const LOCK_PATH: &str = ".agentic/lock.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
}

pub trait Adapter {
    fn id(&self) -> &'static str;
    fn validate_policy(&self, policy: &PolicySpec) -> Result<(), String>;
    fn render(
        &self,
        project: &ProjectSpec,
        policy: &PolicySpec,
    ) -> Result<Vec<GeneratedFile>, String>;
}

pub fn render_adapters(
    adapters: &[&dyn Adapter],
    project: &ProjectSpec,
    policy: &PolicySpec,
) -> Result<Vec<GeneratedFile>, String> {
    let mut ordered: Vec<_> = adapters.iter().collect();
    ordered.sort_by_key(|adapter| adapter.id());
    let mut seen = BTreeSet::new();
    let mut outputs = Vec::new();
    for adapter in ordered {
        if !seen.insert(adapter.id()) {
            return Err(format!("duplicate adapter id {:?}", adapter.id()));
        }
        adapter
            .validate_policy(policy)
            .map_err(|error| format!("adapter {} cannot enforce policy: {error}", adapter.id()))?;
        outputs.extend(adapter.render(project, policy)?);
    }
    validate_outputs(&outputs)?;
    outputs.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(outputs)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RenderLock {
    pub schema_version: u32,
    pub project_sha256: String,
    pub policy_sha256: String,
    pub files: BTreeMap<String, String>,
}

pub fn apply_render(
    root: &Path,
    project_sha256: &str,
    policy_sha256: &str,
    outputs: Vec<GeneratedFile>,
    check_only: bool,
) -> Result<RenderLock, String> {
    validate_outputs(&outputs)?;
    let lock_path = root.join(LOCK_PATH);
    let previous = read_lock(&lock_path)?;
    let next = build_lock(project_sha256, policy_sha256, &outputs);

    for output in &outputs {
        let relative = normalized_path(&output.path)?;
        let target = root.join(&output.path);
        if target.exists() {
            let current = fs::read(&target).map_err(|error| {
                format!("cannot read generated file {}: {error}", target.display())
            })?;
            let current_hash = hex_sha256(&current);
            match previous.as_ref().and_then(|lock| lock.files.get(&relative)) {
                Some(owned_hash) if owned_hash != &current_hash => {
                    return Err(format!(
                        "generated file modified: {relative} (locked {owned_hash}, current {current_hash})"
                    ));
                }
                None if current != output.bytes => {
                    return Err(format!("refusing to overwrite unmanaged file: {relative}"));
                }
                _ => {}
            }
        }
        if check_only
            && (!target.is_file()
                || fs::read(&target)
                    .map_err(|error| format!("cannot read {}: {error}", target.display()))?
                    != output.bytes)
        {
            return Err(format!("generated output is out of date: {relative}"));
        }
    }

    if let Some(previous) = &previous {
        let current_paths: BTreeSet<_> = next.files.keys().collect();
        if let Some(stale) = previous
            .files
            .keys()
            .find(|path| !current_paths.contains(path))
        {
            return Err(format!(
                "generated output is stale and requires explicit clean: {stale}"
            ));
        }
    }

    if check_only {
        if previous.as_ref() != Some(&next) {
            return Err("generated lock is out of date".into());
        }
        return Ok(next);
    }

    for output in outputs {
        let target = root.join(output.path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::write(&target, output.bytes)
            .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    }
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let bytes = serde_json::to_vec_pretty(&next)
        .map_err(|error| format!("cannot serialize generated lock: {error}"))?;
    fs::write(&lock_path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", lock_path.display()))?;
    Ok(next)
}

pub fn preflight_new_render(root: &Path, outputs: &[GeneratedFile]) -> Result<(), String> {
    validate_outputs(outputs)?;
    for output in outputs {
        let relative = normalized_path(&output.path)?;
        let target = root.join(&output.path);
        if target.exists() {
            let current = fs::read(&target).map_err(|error| {
                format!("cannot read generated file {}: {error}", target.display())
            })?;
            if current != output.bytes {
                return Err(format!("refusing to overwrite unmanaged file: {relative}"));
            }
        }
    }
    Ok(())
}

fn build_lock(project_sha256: &str, policy_sha256: &str, outputs: &[GeneratedFile]) -> RenderLock {
    RenderLock {
        schema_version: 1,
        project_sha256: project_sha256.into(),
        policy_sha256: policy_sha256.into(),
        files: outputs
            .iter()
            .map(|output| {
                (
                    normalized_path(&output.path).expect("validated output path"),
                    hex_sha256(&output.bytes),
                )
            })
            .collect(),
    }
}

fn read_lock(path: &Path) -> Result<Option<RenderLock>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| format!("invalid generated lock {}: {error}", path.display()))
}

fn validate_outputs(outputs: &[GeneratedFile]) -> Result<(), String> {
    let mut paths = BTreeSet::new();
    for output in outputs {
        let path = normalized_path(&output.path)?;
        if !paths.insert(path.clone()) {
            return Err(format!("multiple adapters generated the same path: {path}"));
        }
        if path == LOCK_PATH {
            return Err("adapter may not generate the lock file".into());
        }
    }
    Ok(())
}

fn normalized_path(path: &Path) -> Result<String, String> {
    if path.as_os_str().is_empty()
        || path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(format!(
            "generated path must stay inside the repository: {}",
            path.display()
        ));
    }
    Ok(path
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => Some(value.to_string_lossy()),
            Component::CurDir => None,
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{
        BinaryCapability, CapabilityProfile, DestructiveCapability, FilesystemCapability,
    };
    use crate::spec::{Check, Profile, Project};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn root(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = PathBuf::from("target")
            .join("render-tests")
            .join(format!("{name}-{nonce}"));
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn output(bytes: &[u8]) -> Vec<GeneratedFile> {
        vec![GeneratedFile {
            path: "generated/config.json".into(),
            bytes: bytes.to_vec(),
        }]
    }

    struct GoldenAdapter;

    impl Adapter for GoldenAdapter {
        fn id(&self) -> &'static str {
            "golden"
        }

        fn validate_policy(&self, _policy: &PolicySpec) -> Result<(), String> {
            Ok(())
        }

        fn render(
            &self,
            project: &ProjectSpec,
            _policy: &PolicySpec,
        ) -> Result<Vec<GeneratedFile>, String> {
            Ok(vec![GeneratedFile {
                path: "generated/project.json".into(),
                bytes: format!("{{\"name\":\"{}\"}}\n", project.project.name).into_bytes(),
            }])
        }
    }

    struct UnsupportedAdapter;

    impl Adapter for UnsupportedAdapter {
        fn id(&self) -> &'static str {
            "unsupported"
        }

        fn validate_policy(&self, _policy: &PolicySpec) -> Result<(), String> {
            Err("network deny is permission-only".into())
        }

        fn render(
            &self,
            _project: &ProjectSpec,
            _policy: &PolicySpec,
        ) -> Result<Vec<GeneratedFile>, String> {
            unreachable!("policy validation must fail before render")
        }
    }

    fn specs() -> (ProjectSpec, PolicySpec) {
        (
            ProjectSpec {
                version: 1,
                project: Project {
                    name: "example".into(),
                    instructions: "AGENTS.md".into(),
                },
                checks: BTreeMap::from([(
                    "unit".into(),
                    Check {
                        argv: vec!["test".into()],
                        required: true,
                        timeout: "1m".into(),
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
            },
            PolicySpec {
                version: 1,
                profiles: BTreeMap::from([(
                    "local-coding".into(),
                    CapabilityProfile {
                        filesystem: FilesystemCapability::Workspace,
                        network: BinaryCapability::Deny,
                        external_write: BinaryCapability::Deny,
                        destructive_actions: DestructiveCapability::Deny,
                        risk_acknowledgements: Vec::new(),
                        permission_bypass: false,
                    },
                )]),
                threats: BTreeMap::new(),
                integrations: BTreeMap::new(),
                credentials: Vec::new(),
            },
        )
    }

    #[test]
    fn adapter_output_matches_golden_bytes() {
        let (project, policy) = specs();
        let outputs = render_adapters(&[&GoldenAdapter], &project, &policy).unwrap();
        assert_eq!(outputs[0].path, PathBuf::from("generated/project.json"));
        assert_eq!(outputs[0].bytes, b"{\"name\":\"example\"}\n");
    }

    #[test]
    fn unsupported_policy_mapping_fails_closed() {
        let (project, policy) = specs();
        let error = render_adapters(&[&UnsupportedAdapter], &project, &policy).unwrap_err();
        assert!(error.contains("cannot enforce policy"));
        assert!(error.contains("network deny"));
    }

    #[test]
    fn render_is_idempotent_and_checkable() {
        let root = root("idempotent");
        let first = apply_render(&root, "project", "policy", output(b"one"), false).unwrap();
        let second = apply_render(&root, "project", "policy", output(b"one"), false).unwrap();
        assert_eq!(first, second);
        apply_render(&root, "project", "policy", output(b"one"), true).unwrap();
    }

    #[test]
    fn refuses_modified_generated_file() {
        let root = root("modified");
        apply_render(&root, "project", "policy", output(b"one"), false).unwrap();
        fs::write(root.join("generated/config.json"), b"local edit").unwrap();
        assert!(
            apply_render(&root, "project", "policy", output(b"two"), false)
                .unwrap_err()
                .contains("generated file modified")
        );
    }

    #[test]
    fn check_detects_outdated_source_hash() {
        let root = root("outdated");
        apply_render(&root, "project", "policy", output(b"one"), false).unwrap();
        assert!(
            apply_render(&root, "new-project", "policy", output(b"one"), true)
                .unwrap_err()
                .contains("lock is out of date")
        );
    }

    #[test]
    fn rejects_path_escape() {
        let root = root("escape");
        assert!(
            apply_render(
                &root,
                "project",
                "policy",
                vec![GeneratedFile {
                    path: "../outside".into(),
                    bytes: vec![],
                }],
                false,
            )
            .is_err()
        );
    }

    #[test]
    fn new_render_preflight_refuses_unmanaged_conflict() {
        let root = root("preflight");
        fs::create_dir_all(root.join("generated")).unwrap();
        fs::write(root.join("generated/config.json"), b"local").unwrap();
        assert!(
            preflight_new_render(&root, &output(b"generated"))
                .unwrap_err()
                .contains("unmanaged")
        );
    }
}
