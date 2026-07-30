use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Termination {
    Exited,
    TimedOut,
    Cancelled,
}

#[derive(Debug)]
pub struct RunOutput {
    pub exit_code: Option<i32>,
    pub duration: Duration,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub termination: Termination,
}

pub fn run(
    argv: &[String],
    cwd: &Path,
    timeout: Duration,
    cancelled: &AtomicBool,
) -> Result<RunOutput, String> {
    if argv.is_empty() || argv[0].is_empty() {
        return Err("argv must contain a non-empty executable".into());
    }

    let started = Instant::now();
    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start {:?}: {error}", argv[0]))?;

    let termination = loop {
        if cancelled.load(Ordering::SeqCst) {
            child
                .kill()
                .map_err(|error| format!("cannot terminate cancelled process: {error}"))?;
            break Termination::Cancelled;
        }
        if started.elapsed() >= timeout {
            child
                .kill()
                .map_err(|error| format!("cannot terminate timed-out process: {error}"))?;
            break Termination::TimedOut;
        }
        match child
            .try_wait()
            .map_err(|error| format!("cannot poll child process: {error}"))?
        {
            Some(_) => break Termination::Exited,
            None => std::thread::sleep(Duration::from_millis(10)),
        }
    };

    let output = child
        .wait_with_output()
        .map_err(|error| format!("cannot collect child output: {error}"))?;

    Ok(RunOutput {
        exit_code: output.status.code(),
        duration: started.elapsed(),
        stdout: output.stdout,
        stderr: output.stderr,
        termination,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn portable_sleep_command() -> Vec<String> {
        if cfg!(windows) {
            vec![
                "powershell.exe".into(),
                "-NoProfile".into(),
                "-NonInteractive".into(),
                "-Command".into(),
                "Start-Sleep -Seconds 5".into(),
            ]
        } else {
            vec!["sleep".into(), "5".into()]
        }
    }

    #[test]
    fn runs_argv_without_shell_parsing() {
        let argv = vec!["rustc".into(), "--version".into()];
        let result = run(
            &argv,
            Path::new("."),
            Duration::from_secs(10),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(result.termination, Termination::Exited);
        assert_eq!(result.exit_code, Some(0));
        assert!(String::from_utf8_lossy(&result.stdout).contains("rustc"));
    }

    #[test]
    fn terminates_on_timeout() {
        let result = run(
            &portable_sleep_command(),
            Path::new("."),
            Duration::from_millis(50),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(result.termination, Termination::TimedOut);
        assert!(result.duration < Duration::from_secs(3));
    }

    #[test]
    fn terminates_on_cancellation() {
        let cancelled = Arc::new(AtomicBool::new(false));
        let signal = Arc::clone(&cancelled);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            signal.store(true, Ordering::SeqCst);
        });
        let result = run(
            &portable_sleep_command(),
            Path::new("."),
            Duration::from_secs(10),
            &cancelled,
        )
        .unwrap();
        assert_eq!(result.termination, Termination::Cancelled);
        assert!(result.duration < Duration::from_secs(3));
    }
}
