use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

pub fn compatibility_diagnostics(root: &Path) -> Result<Vec<Diagnostic>, String> {
    let mut diagnostics = Vec::new();
    if root.join(".codex/skills").is_dir() {
        diagnostics.push(Diagnostic {
            code: "codex-legacy-skill-path",
            path: ".codex/skills".into(),
            message: "Codex repo skills are discovered from .agents/skills; run `agentic-kit migrate --dry-run` before moving locally modified skills.".into(),
        });
    }

    let config = root.join(".codex/config.toml");
    if config.is_file() {
        let contents = fs::read_to_string(&config)
            .map_err(|error| format!("cannot read {}: {error}", config.display()))?;
        for (needle, code, message) in [
            (
                "multi_agent",
                "codex-redundant-multi-agent",
                "Remove the multi-agent enable flag; current Codex enables agents by default.",
            ),
            (
                "project_doc_max_bytes = 32768",
                "codex-redundant-doc-limit",
                "Remove project_doc_max_bytes=32768 because it repeats the documented default.",
            ),
        ] {
            if contents.contains(needle) {
                diagnostics.push(Diagnostic {
                    code,
                    path: ".codex/config.toml".into(),
                    message: message.into(),
                });
            }
        }
    }
    Ok(diagnostics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn detects_legacy_codex_layout_and_defaults() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new("target")
            .join("doctor-tests")
            .join(nonce.to_string());
        fs::create_dir_all(root.join(".codex/skills/example")).unwrap();
        fs::write(
            root.join(".codex/config.toml"),
            "[features]\nmulti_agent = true\nproject_doc_max_bytes = 32768\n",
        )
        .unwrap();
        let diagnostics = compatibility_diagnostics(&root).unwrap();
        assert_eq!(diagnostics.len(), 3);
        assert_eq!(diagnostics[0].code, "codex-legacy-skill-path");
    }
}
