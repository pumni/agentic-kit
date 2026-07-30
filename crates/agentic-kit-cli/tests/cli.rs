use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn fixture_dir(name: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{nonce}"));
    fs::create_dir_all(&path).unwrap();
    path
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn validate_rejects_an_invalid_project() {
    let fixture = fixture_dir("invalid-project");
    let config = fixture.join("project.yaml");
    fs::write(
        &config,
        "version: 1\nproject:\n  name: example\n  instructions: AGENTS.md\nchecks: {}\nprofiles: {}\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_agentic-kit"))
        .args(["validate", "--config"])
        .arg(&config)
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("at least one check"));
}

#[test]
fn verify_records_a_failed_required_check() {
    let fixture = fixture_dir("failed-check");
    let config = fixture.join("project.yaml");
    let relative_output = format!(
        "target/tmp/{}",
        fixture.file_name().unwrap().to_string_lossy()
    );
    fs::write(
        &config,
        r#"version: 1
project:
  name: example
  instructions: AGENTS.md
checks:
  failing:
    argv: ["rustc", "--definitely-not-a-real-option"]
    required: true
    timeout: 10s
profiles:
  handoff:
    checks: [failing]
"#,
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_agentic-kit"))
        .args(["verify", "--config"])
        .arg(&config)
        .args(["--policy"])
        .arg(repository_root().join(".agentic/policy.yaml"))
        .args(["--profile", "handoff", "--task-id", "TEST", "--output"])
        .arg(&relative_output)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));

    let bundle_path = String::from_utf8(output.stdout).unwrap();
    let bundle_path = PathBuf::from(bundle_path.trim());
    let bundle: Value =
        serde_json::from_slice(&fs::read(bundle_path).expect("evidence bundle must exist"))
            .unwrap();
    assert_eq!(bundle["result"], "failed");
    assert_eq!(bundle["checks"][0]["result"], "failed");
    assert_eq!(bundle["checks"][0]["exitCode"], 1);
}

#[test]
fn verify_rejects_output_outside_repository() {
    let config = repository_root().join(".agentic/project.yaml");
    let output = Command::new(env!("CARGO_BIN_EXE_agentic-kit"))
        .args(["verify", "--config"])
        .arg(config)
        .args(["--policy"])
        .arg(repository_root().join(".agentic/policy.yaml"))
        .args(["--output", "../outside"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("repository-relative"));
}

#[test]
fn pack_add_updates_only_canonical_project_spec() {
    let fixture = fixture_dir("pack-add");
    let config = fixture.join("project.yaml");
    fs::write(
        &config,
        r#"version: 1
project:
  name: example
  instructions: AGENTS.md
checks:
  unit:
    argv: ["cargo", "test"]
    required: true
    timeout: 1m
profiles:
  handoff:
    checks: [unit]
"#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_agentic-kit"))
        .args(["pack", "add", "database-migration", "--config"])
        .arg(&config)
        .output()
        .unwrap();
    assert!(output.status.success());
    let updated = fs::read_to_string(config).unwrap();
    assert!(updated.contains("database-migration"));
    assert!(!fixture.join(".agents").exists());
}
