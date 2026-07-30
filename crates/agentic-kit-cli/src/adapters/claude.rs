use crate::pack;
use crate::policy::{BinaryCapability, CapabilityProfile, FilesystemCapability, PolicySpec};
use crate::render::{Adapter, GeneratedFile};
use crate::spec::ProjectSpec;
use serde_json::json;

pub struct ClaudeAdapter {
    profile: String,
}

impl ClaudeAdapter {
    pub fn new(profile: String) -> Self {
        Self { profile }
    }

    fn capabilities<'a>(&self, policy: &'a PolicySpec) -> Result<&'a CapabilityProfile, String> {
        policy
            .profiles
            .get(&self.profile)
            .ok_or_else(|| format!("unknown policy profile {:?}", self.profile))
    }
}

impl Adapter for ClaudeAdapter {
    fn id(&self) -> &'static str {
        "claude"
    }

    fn validate_policy(&self, policy: &PolicySpec) -> Result<(), String> {
        let capabilities = self.capabilities(policy)?;
        if capabilities.network == BinaryCapability::Deny {
            return Err(
                "project settings cannot enforce network strictAllowlist; use managed settings or a container"
                    .into(),
            );
        }
        if capabilities.external_write == BinaryCapability::Deny {
            return Err(
                "network-enabled project settings cannot guarantee external_write deny".into(),
            );
        }
        if capabilities.filesystem == FilesystemCapability::Full {
            return Err(
                "Claude project sandbox cannot express required full-filesystem semantics".into(),
            );
        }
        Ok(())
    }

    fn render(
        &self,
        project: &ProjectSpec,
        policy: &PolicySpec,
    ) -> Result<Vec<GeneratedFile>, String> {
        let _capabilities = self.capabilities(policy)?;
        let settings = json!({
            "$schema": "https://json.schemastore.org/claude-code-settings.json",
            "sandbox": {
                "enabled": true,
                "failIfUnavailable": true,
                "autoAllowBashIfSandboxed": false,
                "allowUnsandboxedCommands": false
            }
        });
        let mut settings_bytes = serde_json::to_vec_pretty(&settings)
            .map_err(|error| format!("cannot serialize Claude settings: {error}"))?;
        settings_bytes.push(b'\n');
        let mut outputs = vec![
            GeneratedFile {
                path: "CLAUDE.md".into(),
                bytes: b"@AGENTS.md\n".to_vec(),
            },
            GeneratedFile {
                path: ".claude/settings.json".into(),
                bytes: settings_bytes,
            },
        ];
        outputs.extend(pack::generated("claude", &project.packs)?);
        Ok(outputs)
    }
}
