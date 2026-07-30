use crate::pack;
use crate::policy::{
    BinaryCapability, CapabilityProfile, DestructiveCapability, FilesystemCapability, PolicySpec,
};
use crate::render::{Adapter, GeneratedFile};
use crate::spec::ProjectSpec;
use serde_json::json;

enum Dialect {
    Stable,
    V2,
}

pub struct OpenCodeAdapter {
    profile: String,
    dialect: Dialect,
}

impl OpenCodeAdapter {
    pub fn new(profile: String, channel: &str, experimental: bool) -> Result<Self, String> {
        let dialect = match channel {
            "stable" => Dialect::Stable,
            "v2" if experimental => Dialect::V2,
            "v2" => return Err("opencode v2 requires experimental: true".into()),
            _ => return Err(format!("unsupported OpenCode channel {channel:?}")),
        };
        Ok(Self { profile, dialect })
    }

    fn capabilities<'a>(&self, policy: &'a PolicySpec) -> Result<&'a CapabilityProfile, String> {
        policy
            .profiles
            .get(&self.profile)
            .ok_or_else(|| format!("unknown policy profile {:?}", self.profile))
    }
}

impl Adapter for OpenCodeAdapter {
    fn id(&self) -> &'static str {
        "opencode"
    }

    fn validate_policy(&self, policy: &PolicySpec) -> Result<(), String> {
        let capabilities = self.capabilities(policy)?;
        if capabilities.filesystem != FilesystemCapability::Full {
            return Err(
                "OpenCode permissions do not enforce an OS-level filesystem boundary".into(),
            );
        }
        if capabilities.network == BinaryCapability::Deny {
            return Err("OpenCode permissions do not enforce OS-level egress denial".into());
        }
        Ok(())
    }

    fn render(
        &self,
        project: &ProjectSpec,
        policy: &PolicySpec,
    ) -> Result<Vec<GeneratedFile>, String> {
        let capabilities = self.capabilities(policy)?;
        let shell_effect = match capabilities.destructive_actions {
            DestructiveCapability::Deny => "deny",
            DestructiveCapability::Approval => "ask",
            DestructiveCapability::Allow => "allow",
        };
        let value = match self.dialect {
            Dialect::Stable => json!({
                "$schema": "https://opencode.ai/config.json",
                "permission": {
                    "bash": shell_effect,
                    "edit": "allow"
                }
            }),
            Dialect::V2 => json!({
                "$schema": "https://opencode.ai/v2/config.json",
                "permissions": [
                    {"action": "shell", "resource": "*", "effect": shell_effect},
                    {"action": "edit", "resource": "*", "effect": "allow"}
                ]
            }),
        };
        let mut bytes = serde_json::to_vec_pretty(&value)
            .map_err(|error| format!("cannot serialize OpenCode config: {error}"))?;
        bytes.push(b'\n');
        let mut outputs = vec![GeneratedFile {
            path: "opencode.json".into(),
            bytes,
        }];
        outputs.extend(pack::generated("opencode", &project.packs)?);
        Ok(outputs)
    }
}
