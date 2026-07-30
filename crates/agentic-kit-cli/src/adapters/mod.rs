mod claude;
mod codex;
mod opencode;

use crate::render::Adapter;
use crate::spec::AdapterSelection;

pub fn create(id: &str, selection: &AdapterSelection) -> Result<Box<dyn Adapter>, String> {
    match id {
        "claude" => Ok(Box::new(claude::ClaudeAdapter::new(
            selection.policy_profile.clone(),
        ))),
        "codex" => Ok(Box::new(codex::CodexAdapter::new(
            selection.policy_profile.clone(),
        ))),
        "opencode" => Ok(Box::new(opencode::OpenCodeAdapter::new(
            selection.policy_profile.clone(),
            selection.channel.as_deref().unwrap_or("stable"),
            selection.experimental,
        )?)),
        _ => Err(format!("unsupported adapter {id:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{
        BinaryCapability, CapabilityProfile, DestructiveCapability, FilesystemCapability,
        PolicySpec,
    };
    use crate::render::render_adapters;
    use crate::spec::{Check, Profile, Project, ProjectSpec};
    use std::collections::BTreeMap;

    fn project() -> ProjectSpec {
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
        }
    }

    fn policy(filesystem: FilesystemCapability, network: BinaryCapability) -> PolicySpec {
        PolicySpec {
            version: 1,
            profiles: BTreeMap::from([(
                "local-coding".into(),
                CapabilityProfile {
                    filesystem,
                    network,
                    external_write: BinaryCapability::Deny,
                    destructive_actions: DestructiveCapability::Deny,
                    risk_acknowledgements: Vec::new(),
                    permission_bypass: false,
                },
            )]),
            threats: BTreeMap::new(),
            integrations: BTreeMap::new(),
            credentials: Vec::new(),
        }
    }

    fn permissive_policy() -> PolicySpec {
        PolicySpec {
            version: 1,
            profiles: BTreeMap::from([(
                "local-coding".into(),
                CapabilityProfile {
                    filesystem: FilesystemCapability::Full,
                    network: BinaryCapability::Allow,
                    external_write: BinaryCapability::Allow,
                    destructive_actions: DestructiveCapability::Approval,
                    risk_acknowledgements: Vec::new(),
                    permission_bypass: false,
                },
            )]),
            threats: BTreeMap::new(),
            integrations: BTreeMap::new(),
            credentials: Vec::new(),
        }
    }

    fn selection() -> AdapterSelection {
        AdapterSelection {
            enabled: true,
            policy_profile: "local-coding".into(),
            channel: None,
            experimental: false,
        }
    }

    #[test]
    fn codex_golden_has_no_redundant_defaults() {
        let adapter = create("codex", &selection()).unwrap();
        let project = project();
        let policy = policy(FilesystemCapability::Workspace, BinaryCapability::Deny);
        let outputs = render_adapters(&[adapter.as_ref()], &project, &policy).unwrap();
        let config = outputs
            .iter()
            .find(|output| output.path == std::path::Path::new(".codex/config.toml"))
            .unwrap();
        assert_eq!(
            config.bytes,
            include_bytes!("../../testdata/adapters/codex/config.toml")
        );
        let text = String::from_utf8_lossy(&config.bytes);
        assert!(!text.contains("multi_agent"));
        assert!(!text.contains("project_doc_max_bytes"));
    }

    #[test]
    fn claude_network_deny_fails_closed() {
        let adapter = create("claude", &selection()).unwrap();
        let error = render_adapters(
            &[adapter.as_ref()],
            &project(),
            &policy(FilesystemCapability::Workspace, BinaryCapability::Deny),
        )
        .unwrap_err();
        assert!(error.contains("strictAllowlist"));
    }

    #[test]
    fn opencode_strict_policy_fails_closed() {
        let adapter = create("opencode", &selection()).unwrap();
        let error = render_adapters(
            &[adapter.as_ref()],
            &project(),
            &policy(FilesystemCapability::Workspace, BinaryCapability::Deny),
        )
        .unwrap_err();
        assert!(error.contains("filesystem boundary"));
    }

    #[test]
    fn opencode_v2_requires_explicit_experimental_flag() {
        let mut selection = selection();
        selection.channel = Some("v2".into());
        assert!(create("opencode", &selection).is_err());
        selection.experimental = true;
        assert!(create("opencode", &selection).is_ok());
    }

    #[test]
    fn claude_output_matches_compatibility_fixture() {
        let mut policy = permissive_policy();
        policy.profiles.get_mut("local-coding").unwrap().filesystem =
            FilesystemCapability::Workspace;
        let adapter = create("claude", &selection()).unwrap();
        let outputs = render_adapters(&[adapter.as_ref()], &project(), &policy).unwrap();
        let settings = outputs
            .iter()
            .find(|output| output.path == std::path::Path::new(".claude/settings.json"))
            .unwrap();
        assert_eq!(
            settings.bytes,
            include_bytes!("../../testdata/adapters/claude/settings.json")
        );
    }

    #[test]
    fn opencode_dialects_match_separate_fixtures() {
        for (channel, experimental, fixture) in [
            (
                "stable",
                false,
                include_bytes!("../../testdata/adapters/opencode-stable/opencode.json").as_slice(),
            ),
            (
                "v2",
                true,
                include_bytes!("../../testdata/adapters/opencode-v2/opencode.json").as_slice(),
            ),
        ] {
            let mut selection = selection();
            selection.channel = Some(channel.into());
            selection.experimental = experimental;
            let adapter = create("opencode", &selection).unwrap();
            let outputs =
                render_adapters(&[adapter.as_ref()], &project(), &permissive_policy()).unwrap();
            assert_eq!(outputs[0].bytes, fixture);
        }
    }
}
