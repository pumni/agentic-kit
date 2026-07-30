use crate::pack;
use crate::policy::{
    BinaryCapability, CapabilityProfile, DestructiveCapability, FilesystemCapability, PolicySpec,
};
use crate::render::{Adapter, GeneratedFile};
use crate::spec::ProjectSpec;

pub struct CodexAdapter {
    profile: String,
}

impl CodexAdapter {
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

impl Adapter for CodexAdapter {
    fn id(&self) -> &'static str {
        "codex"
    }

    fn validate_policy(&self, policy: &PolicySpec) -> Result<(), String> {
        let capabilities = self.capabilities(policy)?;
        if capabilities.filesystem == FilesystemCapability::Full
            && capabilities.destructive_actions != DestructiveCapability::Allow
        {
            return Err("full filesystem cannot enforce destructive_actions != allow".into());
        }
        if capabilities.network == BinaryCapability::Allow
            && capabilities.external_write == BinaryCapability::Deny
        {
            return Err("network allow cannot guarantee external_write deny".into());
        }
        Ok(())
    }

    fn render(
        &self,
        project: &ProjectSpec,
        policy: &PolicySpec,
    ) -> Result<Vec<GeneratedFile>, String> {
        let capabilities = self.capabilities(policy)?;
        let sandbox_mode = match capabilities.filesystem {
            FilesystemCapability::ReadOnly => "read-only",
            FilesystemCapability::Workspace => "workspace-write",
            FilesystemCapability::Full => "danger-full-access",
        };
        let mut config = format!("sandbox_mode = \"{sandbox_mode}\"\n");
        if capabilities.destructive_actions == DestructiveCapability::Approval {
            config.push_str("approval_policy = \"on-request\"\n");
        }
        if capabilities.filesystem == FilesystemCapability::Workspace {
            config.push_str("\n[sandbox_workspace_write]\n");
            config.push_str(&format!(
                "network_access = {}\n",
                capabilities.network == BinaryCapability::Allow
            ));
        }
        let mut outputs = vec![
            GeneratedFile {
                path: "AGENTS.md".into(),
                bytes: format!(
                    "# Repository Agent Guide\n\nProject: {}\n\nCanonical contract: `.agentic/project.yaml` and `.agentic/policy.yaml`.\nRun `agentic-kit doctor` before work and `agentic-kit verify --profile handoff` before handoff.\n",
                    project.project.name
                )
                .into_bytes(),
            },
            GeneratedFile {
                path: ".codex/config.toml".into(),
                bytes: config.into_bytes(),
            },
        ];
        outputs.extend(pack::generated("codex", &project.packs)?);
        Ok(outputs)
    }
}
