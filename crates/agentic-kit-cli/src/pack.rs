use crate::render::GeneratedFile;
use crate::spec::load_project;
use std::fs;
use std::path::{Path, PathBuf};

pub const DATABASE_MIGRATION: &str = "database-migration";

const DATABASE_MIGRATION_SKILL: &str = include_str!("../../../packs/database-migration/SKILL.md");

pub fn add(project_path: &Path, id: &str) -> Result<bool, String> {
    validate_id(id)?;
    let mut loaded = load_project(project_path)?;
    if loaded.spec.packs.iter().any(|pack| pack == id) {
        return Ok(false);
    }
    loaded.spec.packs.push(id.into());
    loaded.spec.packs.sort();
    let bytes = serde_yaml_ng::to_string(&loaded.spec)
        .map_err(|error| format!("cannot serialize project spec: {error}"))?;
    fs::write(project_path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", project_path.display()))?;
    Ok(true)
}

pub fn generated(tool: &str, packs: &[String]) -> Result<Vec<GeneratedFile>, String> {
    let mut outputs = Vec::new();
    for id in packs {
        validate_id(id)?;
        let path = match tool {
            "codex" => PathBuf::from(".agents/skills/database-migration/SKILL.md"),
            "claude" => PathBuf::from(".claude/skills/database-migration/SKILL.md"),
            "opencode" => PathBuf::from(".opencode/skills/database-migration/SKILL.md"),
            _ => return Err(format!("pack {id:?} has no adapter for {tool:?}")),
        };
        outputs.push(GeneratedFile {
            path,
            bytes: DATABASE_MIGRATION_SKILL.as_bytes().to_vec(),
        });
    }
    Ok(outputs)
}

fn validate_id(id: &str) -> Result<(), String> {
    match id {
        DATABASE_MIGRATION => Ok(()),
        _ => Err(format!("unknown optional pack {id:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_pack_uses_documented_skill_path() {
        let outputs = generated("codex", &[DATABASE_MIGRATION.into()]).unwrap();
        assert_eq!(
            outputs[0].path,
            PathBuf::from(".agents/skills/database-migration/SKILL.md")
        );
    }

    #[test]
    fn unknown_pack_fails_closed() {
        assert!(generated("codex", &["generic-reviewer".into()]).is_err());
    }
}
