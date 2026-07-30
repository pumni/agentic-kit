use agentic_kit_cli::adapters;
use agentic_kit_cli::compatibility;
use agentic_kit_cli::doctor::compatibility_diagnostics;
use agentic_kit_cli::eval;
use agentic_kit_cli::evidence::{
    BundleResult, CheckEvidence, CheckResult, Claims, EnvironmentEvidence, EvidenceBundle,
    RepositoryEvidence, read_bundle, write_bundle,
};
use agentic_kit_cli::migrate;
use agentic_kit_cli::pack;
use agentic_kit_cli::policy::load_policy;
use agentic_kit_cli::policy_lint::{LintResult, lint};
use agentic_kit_cli::release;
use agentic_kit_cli::render::{apply_render, render_adapters};
use agentic_kit_cli::runner::{self, Termination};
use agentic_kit_cli::scaffold;
use agentic_kit_cli::spec::{hex_sha256, load_project, parse_duration};
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::AtomicBool;
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    match execute(env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("ERROR: {error}");
            ExitCode::from(2)
        }
    }
}

fn execute(args: Vec<String>) -> Result<u8, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(usage());
    };
    match command {
        "validate" => validate_command(&args[1..]),
        "doctor" => doctor_command(&args[1..]),
        "verify" => verify_command(&args[1..]),
        "render" => render_command(&args[1..]),
        "init" => init_command(&args[1..]),
        "clean" => clean_command(&args[1..]),
        "migrate" => migrate_command(&args[1..]),
        "policy" if args.get(1).map(String::as_str) == Some("lint") => {
            policy_lint_command(&args[2..])
        }
        "eval" if args.get(1).map(String::as_str) == Some("validate") => {
            eval_validate_command(&args[2..])
        }
        "eval" if args.get(1).map(String::as_str) == Some("compare") => {
            eval_compare_command(&args[2..])
        }
        "compatibility" if args.get(1).map(String::as_str) == Some("check") => {
            compatibility_check_command(&args[2..])
        }
        "release" if args.get(1).map(String::as_str) == Some("sbom") => {
            release_sbom_command(&args[2..])
        }
        "pack" if args.get(1).map(String::as_str) == Some("add") => pack_add_command(&args[2..]),
        "evidence" if args.get(1).map(String::as_str) == Some("show") => {
            evidence_show_command(&args[2..])
        }
        "--version" | "-V" | "version" => {
            println!("agentic-kit {VERSION}");
            Ok(0)
        }
        "--help" | "-h" | "help" => {
            println!("{}", usage());
            Ok(0)
        }
        _ => Err(format!("unknown command {command:?}\n\n{}", usage())),
    }
}

fn usage() -> String {
    [
        "Usage:",
        "  agentic-kit validate [--config PATH]",
        "  agentic-kit doctor [--config PATH]",
        "  agentic-kit verify [--config PATH] [--policy PATH] [--profile NAME] [--task-id ID] [--output DIR]",
        "  agentic-kit render [--config PATH] [--policy PATH] [--check]",
        "  agentic-kit init [--name NAME] [--tools TOOL,TOOL]",
        "  agentic-kit clean [--apply]",
        "  agentic-kit migrate [--apply]",
        "  agentic-kit policy lint [--policy PATH]",
        "  agentic-kit eval validate [--corpus PATH]",
        "  agentic-kit eval compare [--corpus PATH] --observations PATH",
        "  agentic-kit compatibility check [--registry PATH]",
        "  agentic-kit release sbom [--output PATH]",
        "  agentic-kit pack add NAME [--config PATH]",
        "  agentic-kit evidence show PATH",
    ]
    .join("\n")
}

fn pack_add_command(args: &[String]) -> Result<u8, String> {
    let Some(name) = args.first() else {
        return Err("pack add requires a pack NAME".into());
    };
    let options = &args[1..];
    validate_options(options, &["--config"])?;
    let path = config_path(options)?;
    let added = pack::add(&path, name)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "pack": name,
            "added": added,
            "next": "agentic-kit render"
        }))
        .map_err(|error| format!("cannot serialize pack result: {error}"))?
    );
    Ok(0)
}

fn compatibility_check_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--registry"])?;
    let path = PathBuf::from(value_option(
        args,
        "--registry",
        Some("compatibility/registry.json"),
    )?);
    let registry = compatibility::load_and_validate(&path)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&registry)
            .map_err(|error| format!("cannot serialize compatibility report: {error}"))?
    );
    Ok(0)
}

fn release_sbom_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--output"])?;
    let output = PathBuf::from(value_option(args, "--output", Some("dist/sbom.cdx.json"))?);
    if output.is_absolute()
        || output
            .components()
            .any(|component| matches!(component, Component::ParentDir))
    {
        return Err("--output must stay inside the repository".into());
    }
    let root = repository_root()?;
    release::generate_sbom(&root, &root.join(&output))?;
    println!("{}", output.display());
    Ok(0)
}

fn eval_validate_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--corpus"])?;
    let path = PathBuf::from(value_option(args, "--corpus", Some("evals/corpus.yaml"))?);
    let corpus = eval::load_corpus(&path)?;
    eval::validate_fixture_paths(&corpus, &repository_root()?)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schemaVersion": 1,
            "result": "valid",
            "fixtures": corpus.fixtures.len(),
            "tasks": corpus.tasks.len()
        }))
        .map_err(|error| format!("cannot serialize eval validation: {error}"))?
    );
    Ok(0)
}

fn eval_compare_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--corpus", "--observations"])?;
    let corpus = eval::load_corpus(Path::new(&value_option(
        args,
        "--corpus",
        Some("evals/corpus.yaml"),
    )?))?;
    eval::validate_fixture_paths(&corpus, &repository_root()?)?;
    let observations =
        eval::load_observations(Path::new(&value_option(args, "--observations", None)?))?;
    let report = eval::compare(&corpus, &observations)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|error| format!("cannot serialize eval report: {error}"))?
    );
    Ok(0)
}

fn policy_lint_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--policy"])?;
    let loaded = load_policy(&policy_path(args)?)?;
    let report = lint(&loaded.policy);
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|error| format!("cannot serialize policy lint result: {error}"))?
    );
    Ok(if report.result == LintResult::Passed {
        0
    } else {
        1
    })
}

fn init_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--name", "--tools"])?;
    let root = repository_root()?;
    let default_name = root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("project");
    let name = value_option(args, "--name", Some(default_name))?;
    let tools_value = value_option(args, "--tools", Some(""))?;
    let tools: Vec<String> = tools_value
        .split(',')
        .filter(|tool| !tool.is_empty())
        .map(str::to_owned)
        .collect();
    let lock = scaffold::init(&root, &name, &tools)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&lock)
            .map_err(|error| format!("cannot serialize init result: {error}"))?
    );
    Ok(0)
}

fn clean_command(args: &[String]) -> Result<u8, String> {
    let apply = match args {
        [] => false,
        [flag] if flag == "--apply" => true,
        _ => return Err("clean accepts only the optional --apply flag".into()),
    };
    let root = repository_root()?;
    let paths = scaffold::clean(&root, apply)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "applied": apply,
            "files": paths
        }))
        .map_err(|error| format!("cannot serialize clean result: {error}"))?
    );
    Ok(0)
}

fn migrate_command(args: &[String]) -> Result<u8, String> {
    let apply = match args {
        [] => false,
        [flag] if flag == "--apply" => true,
        _ => return Err("migrate accepts only the optional --apply flag".into()),
    };
    let root = repository_root()?;
    let report = migrate::migrate(&root, apply)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|error| format!("cannot serialize migration result: {error}"))?
    );
    Ok(0)
}

fn value_option(args: &[String], name: &str, default: Option<&str>) -> Result<String, String> {
    let mut found = None;
    let mut index = 0;
    while index < args.len() {
        if args[index] == name {
            if found.is_some() {
                return Err(format!("option {name} may only be provided once"));
            }
            found = Some(
                args.get(index + 1)
                    .ok_or_else(|| format!("option {name} requires a value"))?
                    .clone(),
            );
            index += 2;
        } else {
            index += 2;
        }
    }
    found
        .or_else(|| default.map(str::to_owned))
        .ok_or_else(|| format!("missing required option {name}"))
}

fn validate_options(args: &[String], allowed: &[&str]) -> Result<(), String> {
    let mut index = 0;
    while index < args.len() {
        let option = &args[index];
        if !allowed.contains(&option.as_str()) {
            return Err(format!("unknown option {option:?}"));
        }
        if args.get(index + 1).is_none() {
            return Err(format!("option {option} requires a value"));
        }
        index += 2;
    }
    Ok(())
}

fn config_path(args: &[String]) -> Result<PathBuf, String> {
    Ok(PathBuf::from(value_option(
        args,
        "--config",
        Some(".agentic/project.yaml"),
    )?))
}

fn policy_path(args: &[String]) -> Result<PathBuf, String> {
    Ok(PathBuf::from(value_option(
        args,
        "--policy",
        Some(".agentic/policy.yaml"),
    )?))
}

fn validate_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--config", "--policy"])?;
    let path = config_path(args)?;
    let policy_path = policy_path(args)?;
    let loaded = load_project(&path)?;
    let policy = load_policy(&policy_path)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "config": path,
            "configSha256": loaded.source_sha256,
            "policy": policy_path,
            "policySha256": policy.source_sha256,
            "result": "valid",
            "schemaVersion": loaded.spec.version
        }))
        .map_err(|error| format!("cannot serialize validation result: {error}"))?
    );
    Ok(0)
}

fn doctor_command(args: &[String]) -> Result<u8, String> {
    validate_options(args, &["--config", "--policy"])?;
    let path = config_path(args)?;
    let policy_path = policy_path(args)?;
    let loaded = load_project(&path)?;
    let policy = load_policy(&policy_path)?;
    let root = repository_root()?;
    let missing_instructions = !root.join(&loaded.spec.project.instructions).is_file();
    let diagnostics = compatibility_diagnostics(&root)?;
    let unconfigured_checks: Vec<_> = loaded
        .spec
        .checks
        .iter()
        .filter(|(_, check)| {
            check.argv.first().map(String::as_str) == Some("agentic-kit-unconfigured-check")
        })
        .map(|(id, _)| id)
        .collect();
    let result =
        if missing_instructions || !diagnostics.is_empty() || !unconfigured_checks.is_empty() {
            "failed"
        } else {
            "passed"
        };
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "config": path,
            "configSha256": loaded.source_sha256,
            "instructions": loaded.spec.project.instructions,
            "instructionsPresent": !missing_instructions,
            "diagnostics": diagnostics,
            "unconfiguredChecks": unconfigured_checks,
            "policy": policy_path,
            "policySha256": policy.source_sha256,
            "repository": root,
            "result": result
        }))
        .map_err(|error| format!("cannot serialize doctor result: {error}"))?
    );
    Ok(
        if missing_instructions || !diagnostics.is_empty() || !unconfigured_checks.is_empty() {
            1
        } else {
            0
        },
    )
}

fn render_command(args: &[String]) -> Result<u8, String> {
    let mut value_args = Vec::new();
    let mut check_only = false;
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--check" {
            if check_only {
                return Err("--check may only be provided once".into());
            }
            check_only = true;
            index += 1;
        } else if args[index] == "--config" || args[index] == "--policy" {
            value_args.push(args[index].clone());
            value_args.push(
                args.get(index + 1)
                    .ok_or_else(|| format!("option {} requires a value", args[index]))?
                    .clone(),
            );
            index += 2;
        } else {
            return Err(format!("unknown option {:?}", args[index]));
        }
    }

    let project = load_project(&config_path(&value_args)?)?;
    let policy = load_policy(&policy_path(&value_args)?)?;
    let root = repository_root()?;
    let selected: Vec<_> = project
        .spec
        .adapters
        .iter()
        .filter(|(_, selection)| selection.enabled)
        .map(|(id, selection)| adapters::create(id, selection))
        .collect::<Result<_, _>>()?;
    let adapter_refs: Vec<_> = selected.iter().map(|adapter| adapter.as_ref()).collect();
    let outputs = render_adapters(&adapter_refs, &project.spec, &policy.policy)?;
    let lock = apply_render(
        &root,
        &project.source_sha256,
        &policy.source_sha256,
        outputs,
        check_only,
    )?;
    println!(
        "{}",
        serde_json::to_string_pretty(&lock)
            .map_err(|error| format!("cannot serialize render result: {error}"))?
    );
    Ok(0)
}

fn verify_command(args: &[String]) -> Result<u8, String> {
    validate_options(
        args,
        &["--config", "--policy", "--profile", "--task-id", "--output"],
    )?;
    let config = config_path(args)?;
    let policy = load_policy(&policy_path(args)?)?;
    let profile_id = value_option(args, "--profile", Some("handoff"))?;
    let task_id = value_option(args, "--task-id", Some(""))?;
    let output_root = PathBuf::from(value_option(args, "--output", Some(".agentic/evidence"))?);
    let loaded = load_project(&config)?;
    let profile = loaded
        .spec
        .profiles
        .get(&profile_id)
        .ok_or_else(|| format!("unknown verification profile {profile_id:?}"))?;
    let root = repository_root()?;
    let repository = repository_evidence(&root)?;
    let run_id = format!(
        "{}-{}",
        &repository.head[..repository.head.len().min(12)],
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| format!("system clock is before Unix epoch: {error}"))?
            .as_millis()
    );
    let bundle_dir = safe_output_root(&root, &output_root)?.join(run_id);
    let logs_dir = bundle_dir.join("logs");
    fs::create_dir_all(&logs_dir)
        .map_err(|error| format!("cannot create evidence directory: {error}"))?;

    let cancelled = AtomicBool::new(false);
    let mut check_evidence = Vec::new();
    let mut passed = true;

    for check_id in &profile.checks {
        let check = loaded
            .spec
            .checks
            .get(check_id)
            .ok_or_else(|| format!("profile references missing check {check_id:?}"))?;
        let timeout = parse_duration(&check.timeout)?;
        let stdout_relative = format!("logs/{check_id}.stdout");
        let stderr_relative = format!("logs/{check_id}.stderr");
        let output = runner::run(&check.argv, &root, timeout, &cancelled);

        let (exit_code, duration_ms, stdout, stderr, result) = match output {
            Ok(output) => {
                let result = match output.termination {
                    Termination::Exited if output.exit_code == Some(0) => CheckResult::Passed,
                    Termination::Exited => CheckResult::Failed,
                    Termination::TimedOut => CheckResult::TimedOut,
                    Termination::Cancelled => CheckResult::Cancelled,
                };
                (
                    output.exit_code,
                    output.duration.as_millis().min(u64::MAX as u128) as u64,
                    output.stdout,
                    output.stderr,
                    result,
                )
            }
            Err(error) => (None, 0, Vec::new(), error.into_bytes(), CheckResult::Failed),
        };
        fs::write(bundle_dir.join(&stdout_relative), stdout)
            .map_err(|error| format!("cannot write stdout artifact: {error}"))?;
        fs::write(bundle_dir.join(&stderr_relative), stderr)
            .map_err(|error| format!("cannot write stderr artifact: {error}"))?;
        if result != CheckResult::Passed {
            passed = false;
        }
        check_evidence.push(CheckEvidence {
            id: check_id.clone(),
            argv: check.argv.clone(),
            exit_code,
            duration_ms,
            stdout: stdout_relative,
            stderr: stderr_relative,
            result,
        });
    }

    let bundle = EvidenceBundle {
        schema_version: 1,
        task_id,
        repository,
        environment: EnvironmentEvidence {
            os: env::consts::OS.into(),
            arch: env::consts::ARCH.into(),
            agent_harness: None,
            harness_version: None,
            kit_version: VERSION.into(),
        },
        config_sha256: loaded.source_sha256,
        policy_sha256: policy.source_sha256,
        checks: check_evidence,
        result: if passed {
            BundleResult::Passed
        } else {
            BundleResult::Failed
        },
        claims: Claims::default(),
    };
    let bundle_path = bundle_dir.join("evidence.json");
    write_bundle(&bundle_path, &bundle)?;
    println!("{}", bundle_path.display());
    Ok(if passed { 0 } else { 1 })
}

fn safe_output_root(root: &Path, output: &Path) -> Result<PathBuf, String> {
    if output.is_absolute()
        || output.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err("--output must be a repository-relative path without '..'".into());
    }
    Ok(root.join(output))
}

fn evidence_show_command(args: &[String]) -> Result<u8, String> {
    if args.len() != 1 {
        return Err("evidence show requires exactly one PATH".into());
    }
    let bundle = read_bundle(Path::new(&args[0]))?;
    println!(
        "{}",
        serde_json::to_string_pretty(&bundle)
            .map_err(|error| format!("cannot serialize evidence: {error}"))?
    );
    Ok(0)
}

fn repository_root() -> Result<PathBuf, String> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&output.stdout).trim(),
    ))
}

fn repository_evidence(root: &Path) -> Result<RepositoryEvidence, String> {
    let head = git_text(root, &["rev-parse", "HEAD"])?;
    let status = git_bytes(root, &["status", "--porcelain=v1"])?;
    let diff = repository_diff_material(root, &status)?;
    Ok(RepositoryEvidence {
        head,
        base: None,
        diff_sha256: hex_sha256(&diff),
        dirty: !status.is_empty(),
    })
}

fn repository_diff_material(root: &Path, status: &[u8]) -> Result<Vec<u8>, String> {
    let mut material = git_bytes(root, &["diff", "--binary", "HEAD"])?;
    material.extend_from_slice(b"\0status\0");
    material.extend_from_slice(status);

    let untracked = git_bytes(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    for path_bytes in untracked
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
    {
        let relative = std::str::from_utf8(path_bytes)
            .map_err(|_| "untracked path is not valid UTF-8".to_string())?;
        let path = root.join(relative);
        if path.is_file() {
            material.extend_from_slice(b"\0untracked\0");
            material.extend_from_slice(path_bytes);
            material.push(0);
            material.extend_from_slice(&fs::read(&path).map_err(|error| {
                format!("cannot read untracked file {}: {error}", path.display())
            })?);
        }
    }
    Ok(material)
}

fn git_text(root: &Path, args: &[&str]) -> Result<String, String> {
    let bytes = git_bytes(root, args)?;
    Ok(String::from_utf8_lossy(&bytes).trim().to_owned())
}

fn git_bytes(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(output.stdout)
}
