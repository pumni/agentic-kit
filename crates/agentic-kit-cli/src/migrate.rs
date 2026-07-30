use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path};
use std::process::Command;

const LEGACY_PAYLOAD: &[&str] = &[
    ".claude/agents",
    ".claude/skills",
    ".claude/hooks/guard_commands.py",
    ".codex/agents",
    ".codex/skills",
    ".opencode/agents",
    ".opencode/commands",
    ".opencode/skills",
    "skills",
    "scripts/create-worktree",
    "examples/github-actions/agent-review.example.yml",
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub schema_version: u32,
    pub dry_run: bool,
    pub commands: BTreeMap<String, MigratedCommand>,
    pub removals: Vec<Removal>,
    pub manual_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MigratedCommand {
    pub argv: Option<Vec<String>>,
    pub shell_required: bool,
    pub risk_acknowledged: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Removal {
    pub path: String,
    pub modified: bool,
}

pub fn migrate(root: &Path, apply: bool) -> Result<MigrationReport, String> {
    let commands = parse_commands(&root.join("scripts/project-commands.conf"))?;
    let mut removals = Vec::new();
    for relative in LEGACY_PAYLOAD {
        let path = root.join(relative);
        if path.exists() {
            removals.push(Removal {
                path: (*relative).into(),
                modified: is_modified(root, relative)?,
            });
        }
    }
    let mut manual_actions = Vec::new();
    for (name, command) in &commands {
        if command.shell_required {
            manual_actions.push(format!(
                "{name} contains shell syntax; convert it manually or acknowledge shell mode"
            ));
        }
    }
    for removal in removals.iter().filter(|removal| removal.modified) {
        manual_actions.push(format!(
            "{} has local modifications and will not be removed",
            removal.path
        ));
    }
    let report = MigrationReport {
        schema_version: 1,
        dry_run: !apply,
        commands,
        removals,
        manual_actions,
    };
    if apply {
        if !report.manual_actions.is_empty() {
            return Err(format!(
                "migration requires manual resolution:\n- {}",
                report.manual_actions.join("\n- ")
            ));
        }
        for removal in &report.removals {
            remove_legacy(root, &removal.path)?;
        }
        let report_path = root.join(".agentic/migration-report.json");
        fs::create_dir_all(report_path.parent().expect("report has parent"))
            .map_err(|error| format!("cannot create .agentic: {error}"))?;
        fs::write(
            &report_path,
            serde_json::to_vec_pretty(&report)
                .map_err(|error| format!("cannot serialize migration report: {error}"))?,
        )
        .map_err(|error| format!("cannot write {}: {error}", report_path.display()))?;
    }
    Ok(report)
}

fn parse_commands(path: &Path) -> Result<BTreeMap<String, MigratedCommand>, String> {
    if !path.is_file() {
        return Ok(BTreeMap::new());
    }
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut commands = BTreeMap::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, raw)) = line.split_once('=') else {
            continue;
        };
        if !name.ends_with("_COMMAND") {
            continue;
        }
        let value = raw.trim().trim_matches('"');
        if value.is_empty() {
            continue;
        }
        let shell_required = value.chars().any(|character| "|;&><$`".contains(character));
        commands.insert(
            name.into(),
            MigratedCommand {
                argv: if shell_required {
                    None
                } else {
                    Some(split_argv(value)?)
                },
                shell_required,
                risk_acknowledged: false,
            },
        );
    }
    Ok(commands)
}

fn split_argv(value: &str) -> Result<Vec<String>, String> {
    let mut argv = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            current.push(character);
            escaped = false;
        } else if character == '\\' && quote != Some('\'') {
            escaped = true;
        } else if let Some(active) = quote {
            if character == active {
                quote = None;
            } else {
                current.push(character);
            }
        } else if character == '\'' || character == '"' {
            quote = Some(character);
        } else if character.is_whitespace() {
            if !current.is_empty() {
                argv.push(std::mem::take(&mut current));
            }
        } else {
            current.push(character);
        }
    }
    if escaped || quote.is_some() {
        return Err(format!("unterminated quote or escape in command {value:?}"));
    }
    if !current.is_empty() {
        argv.push(current);
    }
    Ok(argv)
}

fn is_modified(root: &Path, relative: &str) -> Result<bool, String> {
    let output = Command::new("git")
        .args(["status", "--porcelain=v1", "--", relative])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run git status: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().into());
    }
    Ok(!output.stdout.is_empty())
}

fn remove_legacy(root: &Path, relative: &str) -> Result<(), String> {
    let relative_path = Path::new(relative);
    if relative_path.is_absolute()
        || relative_path
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::RootDir))
    {
        return Err(format!("unsafe migration path {relative:?}"));
    }
    let path = root.join(relative_path);
    if path.is_dir() {
        fs::remove_dir_all(&path)
            .map_err(|error| format!("cannot remove {}: {error}", path.display()))
    } else if path.exists() {
        fs::remove_file(&path).map_err(|error| format!("cannot remove {}: {error}", path.display()))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_argv_and_flags_shell_fragments() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = PathBuf::from("target")
            .join("migration-tests")
            .join(nonce.to_string());
        fs::create_dir_all(root.join("scripts")).unwrap();
        fs::write(
            root.join("scripts/project-commands.conf"),
            "LINT_COMMAND=\"pnpm lint -- --strict\"\nBUILD_COMMAND=\"pnpm build | tee build.log\"\n",
        )
        .unwrap();
        let commands = parse_commands(&root.join("scripts/project-commands.conf")).unwrap();
        assert_eq!(
            commands["LINT_COMMAND"].argv,
            Some(vec![
                "pnpm".into(),
                "lint".into(),
                "--".into(),
                "--strict".into()
            ])
        );
        assert!(commands["BUILD_COMMAND"].shell_required);
        assert!(!commands["BUILD_COMMAND"].risk_acknowledged);
    }

    fn git(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(root)
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn apply_refuses_locally_modified_legacy_files() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = PathBuf::from("target")
            .join("migration-tests")
            .join(format!("modified-{nonce}"));
        fs::create_dir_all(root.join(".codex/skills/example")).unwrap();
        fs::write(root.join(".codex/skills/example/SKILL.md"), "original").unwrap();
        git(&root, &["init", "-q"]);
        git(&root, &["config", "user.email", "test@example.invalid"]);
        git(&root, &["config", "user.name", "Migration Test"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-qm", "fixture"]);
        fs::write(root.join(".codex/skills/example/SKILL.md"), "local edit").unwrap();

        let error = migrate(&root, true).unwrap_err();
        assert!(error.contains("local modifications"));
        assert!(root.join(".codex/skills/example/SKILL.md").is_file());
    }

    #[test]
    fn apply_removes_only_known_unmodified_legacy_paths() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = PathBuf::from("target")
            .join("migration-tests")
            .join(format!("unmodified-{nonce}"));
        fs::create_dir_all(root.join(".codex/skills/example")).unwrap();
        fs::write(root.join(".codex/skills/example/SKILL.md"), "original").unwrap();
        fs::write(root.join("keep.txt"), "keep").unwrap();
        git(&root, &["init", "-q"]);
        git(&root, &["config", "user.email", "test@example.invalid"]);
        git(&root, &["config", "user.name", "Migration Test"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-qm", "fixture"]);

        let report = migrate(&root, true).unwrap();
        assert!(!report.dry_run);
        assert!(!root.join(".codex/skills").exists());
        assert!(root.join("keep.txt").is_file());
        assert!(root.join(".agentic/migration-report.json").is_file());
    }
}
