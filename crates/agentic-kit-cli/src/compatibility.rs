use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CompatibilityRegistry {
    pub schema_version: u32,
    pub tested_date: String,
    pub tools: BTreeMap<String, ToolCompatibility>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolCompatibility {
    pub tool_version: String,
    pub config_dialect: String,
    #[serde(default = "supported")]
    pub status: String,
    pub output: Vec<String>,
    pub capabilities: Vec<String>,
    pub known_semantic_gaps: Vec<String>,
}

fn supported() -> String {
    "supported".into()
}

pub fn load_and_validate(path: &Path) -> Result<CompatibilityRegistry, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let registry: CompatibilityRegistry = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid compatibility registry: {error}"))?;
    if registry.schema_version != 1 {
        return Err("unsupported compatibility registry version".into());
    }
    let date = registry.tested_date.as_bytes();
    if date.len() != 10 || date[4] != b'-' || date[7] != b'-' {
        return Err("testedDate must use YYYY-MM-DD".into());
    }
    for required in ["claude", "codex", "opencode-stable", "opencode-v2"] {
        if !registry.tools.contains_key(required) {
            return Err(format!("compatibility registry is missing {required}"));
        }
    }
    for (id, tool) in &registry.tools {
        if tool.tool_version.is_empty()
            || tool.config_dialect.is_empty()
            || tool.output.is_empty()
            || tool.capabilities.is_empty()
        {
            return Err(format!("compatibility entry {id:?} is incomplete"));
        }
        if !matches!(
            tool.status.as_str(),
            "supported" | "experimental" | "deprecated"
        ) {
            return Err(format!("compatibility entry {id:?} has invalid status"));
        }
    }
    Ok(registry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_registry_is_valid() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compatibility/registry.json");
        let registry = load_and_validate(&path).unwrap();
        assert_eq!(registry.tools["opencode-v2"].status, "experimental");
    }

    #[test]
    fn automation_workflows_are_valid_yaml() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for name in ["verify.yml", "compatibility.yml", "release.yml"] {
            let path = root.join(".github/workflows").join(name);
            let bytes = fs::read(&path).unwrap();
            let _: serde_yaml_ng::Value = serde_yaml_ng::from_slice(&bytes).unwrap();
        }
    }
}
