use crate::adapters;
use crate::policy::{
    BinaryCapability, CapabilityProfile, DestructiveCapability, FilesystemCapability, PolicySpec,
};
use crate::render::{
    Adapter, GeneratedFile, LOCK_PATH, RenderLock, apply_render, preflight_new_render,
    render_adapters,
};
use crate::spec::{AdapterSelection, Check, Profile, Project, ProjectSpec, hex_sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn init(root: &Path, name: &str, tools: &[String]) -> Result<RenderLock, String> {
    let project_path = root.join(".agentic/project.yaml");
    let policy_path = root.join(".agentic/policy.yaml");
    if project_path.exists() || policy_path.exists() || root.join(LOCK_PATH).exists() {
        return Err(
            "Agentic Kit is already initialized; refusing to overwrite canonical files".into(),
        );
    }
    let mut selections = BTreeMap::new();
    for tool in tools {
        if selections.contains_key(tool) {
            return Err(format!("duplicate tool {tool:?}"));
        }
        selections.insert(
            tool.clone(),
            AdapterSelection {
                enabled: true,
                policy_profile: "local-coding".into(),
                channel: None,
                experimental: false,
            },
        );
    }
    let project = ProjectSpec {
        version: 1,
        project: Project {
            name: name.into(),
            instructions: "AGENTS.md".into(),
        },
        checks: BTreeMap::from([(
            "configure-verification".into(),
            Check {
                argv: vec!["agentic-kit-unconfigured-check".into()],
                required: true,
                timeout: "1m".into(),
            },
        )]),
        profiles: BTreeMap::from([(
            "handoff".into(),
            Profile {
                checks: vec!["configure-verification".into()],
                require_clean_exit: true,
            },
        )]),
        adapters: selections,
        packs: Vec::new(),
    };
    let policy = PolicySpec {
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
    };
    let project_bytes = serde_yaml_ng::to_string(&project)
        .map_err(|error| format!("cannot serialize project spec: {error}"))?
        .into_bytes();
    let policy_bytes = serde_yaml_ng::to_string(&policy)
        .map_err(|error| format!("cannot serialize policy spec: {error}"))?
        .into_bytes();
    let selected: Vec<Box<dyn Adapter>> = project
        .adapters
        .iter()
        .filter(|(_, selection)| selection.enabled)
        .map(|(id, selection)| adapters::create(id, selection))
        .collect::<Result<_, _>>()?;
    let refs: Vec<_> = selected.iter().map(|adapter| adapter.as_ref()).collect();
    let mut outputs = render_adapters(&refs, &project, &policy)?;
    if !outputs
        .iter()
        .any(|output| output.path == Path::new("AGENTS.md"))
    {
        outputs.push(GeneratedFile {
            path: "AGENTS.md".into(),
            bytes: contract(name).into_bytes(),
        });
    }
    outputs.push(GeneratedFile {
        path: ".github/workflows/agentic-kit.yml".into(),
        bytes: workflow().as_bytes().to_vec(),
    });
    outputs.sort_by(|left, right| left.path.cmp(&right.path));
    // Validate every adapter and output before creating canonical state. This
    // keeps unsupported policy mappings and unmanaged output conflicts from
    // producing a half-initialized repository.
    preflight_new_render(root, &outputs)?;

    fs::create_dir_all(project_path.parent().expect("project path has parent"))
        .map_err(|error| format!("cannot create .agentic: {error}"))?;
    fs::write(&project_path, &project_bytes)
        .map_err(|error| format!("cannot write {}: {error}", project_path.display()))?;
    if let Err(error) = fs::write(&policy_path, &policy_bytes) {
        let _ = fs::remove_file(&project_path);
        return Err(format!("cannot write {}: {error}", policy_path.display()));
    }
    match apply_render(
        root,
        &hex_sha256(&project_bytes),
        &hex_sha256(&policy_bytes),
        outputs,
        false,
    ) {
        Ok(lock) => Ok(lock),
        Err(error) => {
            let _ = fs::remove_file(&project_path);
            let _ = fs::remove_file(&policy_path);
            Err(error)
        }
    }
}

pub fn clean(root: &Path, apply: bool) -> Result<Vec<PathBuf>, String> {
    let lock_path = root.join(LOCK_PATH);
    let lock: RenderLock = serde_json::from_slice(
        &fs::read(&lock_path)
            .map_err(|error| format!("cannot read {}: {error}", lock_path.display()))?,
    )
    .map_err(|error| format!("invalid {}: {error}", lock_path.display()))?;
    let mut paths = Vec::new();
    for (relative, expected_hash) in &lock.files {
        let path = root.join(relative);
        if path.is_file() {
            let current = fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            if hex_sha256(&current) != *expected_hash {
                return Err(format!(
                    "refusing to clean modified generated file: {relative}"
                ));
            }
            paths.push(PathBuf::from(relative));
        }
    }
    if apply {
        for relative in &paths {
            fs::remove_file(root.join(relative))
                .map_err(|error| format!("cannot remove {}: {error}", relative.display()))?;
        }
        fs::remove_file(lock_path).map_err(|error| format!("cannot remove lock: {error}"))?;
    }
    Ok(paths)
}

fn contract(name: &str) -> String {
    format!(
        "# Repository Agent Guide\n\nProject: {name}\n\nCanonical contract: `.agentic/project.yaml` and `.agentic/policy.yaml`.\nReplace the `configure-verification` check before relying on verification.\nRun `agentic-kit doctor` before work and `agentic-kit verify --profile handoff` before handoff.\n"
    )
}

fn workflow() -> &'static str {
    "name: Agentic Kit\n\non:\n  pull_request:\n  push:\n    branches: [main]\n\npermissions:\n  contents: read\n\njobs:\n  verify:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: agentic-kit validate\n      - run: agentic-kit verify --profile handoff\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn root(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = PathBuf::from("target")
            .join("scaffold-tests")
            .join(format!("{name}-{nonce}"));
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn init_only_emits_selected_tool() {
        let root = root("codex");
        let lock = init(&root, "example", &["codex".into()]).unwrap();
        assert!(root.join(".codex/config.toml").is_file());
        assert!(!root.join(".claude").exists());
        assert!(!root.join("opencode.json").exists());
        assert!(lock.files.len() <= 4);
        let loaded = crate::spec::load_project(&root.join(".agentic/project.yaml")).unwrap();
        assert_eq!(
            loaded.spec.checks["configure-verification"].argv[0],
            "agentic-kit-unconfigured-check"
        );
    }

    #[test]
    fn clean_is_dry_run_and_refuses_modified_files() {
        let root = root("clean");
        init(&root, "example", &["codex".into()]).unwrap();
        let paths = clean(&root, false).unwrap();
        assert!(!paths.is_empty());
        assert!(root.join(".codex/config.toml").is_file());
        fs::write(root.join(".codex/config.toml"), "local edit").unwrap();
        assert!(clean(&root, true).unwrap_err().contains("modified"));
    }

    #[test]
    fn failed_init_does_not_create_canonical_state() {
        let root = root("unsupported");
        let error = init(&root, "example", &["claude".into()]).unwrap_err();
        assert!(error.contains("cannot enforce policy"));
        assert!(!root.join(".agentic/project.yaml").exists());
        assert!(!root.join(".agentic/policy.yaml").exists());
    }
}
