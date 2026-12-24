use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use mki_core::{find_protected_violations, MAX_HOOK_RETRIES};
use serde::{Deserialize, Serialize};

pub const EXIT_PASS: i32 = 0;
pub const EXIT_BLOCK: i32 = 2;

const RETRY_STATE_REL_PATH: &str = ".agents/state/hook-retries.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookEvent {
    PreToolUse,
    PostToolUse,
    Stop,
    ResetRetries,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookOptions {
    pub event: HookEvent,
    pub run_sensors: bool,
    pub repo_root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetryState {
    pub count: u8,
    pub max_retries: u8,
    pub last_reason: Option<String>,
}

impl Default for RetryState {
    fn default() -> Self {
        Self {
            count: 0,
            max_retries: MAX_HOOK_RETRIES,
            last_reason: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookOutcome {
    pub exit_code: i32,
    pub diagnostic: Option<String>,
}

impl HookOutcome {
    pub fn pass() -> Self {
        Self {
            exit_code: EXIT_PASS,
            diagnostic: None,
        }
    }

    pub fn block(diagnostic: String) -> Self {
        Self {
            exit_code: EXIT_BLOCK,
            diagnostic: Some(diagnostic),
        }
    }
}

pub fn parse_args<I, S>(args: I, default_root: PathBuf) -> Result<HookOptions, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter();
    let Some(first) = iter.next() else {
        return Err(
            "usage: mki-hook <pre-tool-use|post-tool-use|stop|reset-retries> [--no-sensors] [--repo <path>]"
                .to_string(),
        );
    };

    let event = match first.as_ref() {
        "pre-tool-use" | "PreToolUse" => HookEvent::PreToolUse,
        "post-tool-use" | "PostToolUse" => HookEvent::PostToolUse,
        "stop" | "Stop" => HookEvent::Stop,
        "reset-retries" => HookEvent::ResetRetries,
        other => {
            return Err(format!(
                "unknown hook event '{other}'; expected pre-tool-use, post-tool-use, stop, or reset-retries"
            ));
        }
    };

    let mut run_sensors = std::env::var("MKI_HOOK_SENSORS")
        .map(|v| v != "0")
        .unwrap_or(true);
    let mut repo_root = default_root;

    while let Some(arg) = iter.next() {
        match arg.as_ref() {
            "--no-sensors" => run_sensors = false,
            "--repo" => {
                let Some(path) = iter.next() else {
                    return Err("--repo requires a path argument".to_string());
                };
                repo_root = PathBuf::from(path.as_ref());
            }
            other => return Err(format!("unknown flag '{other}'")),
        }
    }

    Ok(HookOptions {
        event,
        run_sensors,
        repo_root,
    })
}

pub fn execute_hook(options: &HookOptions) -> HookOutcome {
    let state_path = options.repo_root.join(RETRY_STATE_REL_PATH);

    if options.event == HookEvent::ResetRetries {
        let reset = RetryState::default();
        if let Err(err) = save_retry_state(&state_path, &reset) {
            return HookOutcome::block(format!("[mki-hook] failed to reset retry state: {err}"));
        }
        return HookOutcome::pass();
    }

    let mut retry_state = load_retry_state(&state_path).unwrap_or_default();

    if options.event == HookEvent::PreToolUse && retry_state.count >= retry_state.max_retries {
        let reason = retry_state
            .last_reason
            .as_deref()
            .unwrap_or("previous guardrail failure");
        return HookOutcome::block(format!(
            "[mki-hook:pre-tool-use] SCRAM: retry budget exhausted ({}/{}). Last failure: {reason}. Run `mki-hook reset-retries` after director review.",
            retry_state.count, retry_state.max_retries
        ));
    }

    let changed = match collect_git_changed_paths(&options.repo_root) {
        Ok(paths) => paths,
        Err(err) => {
            return record_failure(
                &state_path,
                &mut retry_state,
                options.event,
                &format!("failed to inspect git diff: {err}"),
            );
        }
    };

    let violations = find_protected_violations(&changed);
    if !violations.is_empty() {
        let list = violations.join(", ");
        return record_failure(
            &state_path,
            &mut retry_state,
            options.event,
            &format!(
                "PROTECTED PATH TAMPERING DETECTED: [{list}]. Revert changes to protected governance/hook/oracle/linter files immediately."
            ),
        );
    }

    if options.event == HookEvent::Stop && options.run_sensors {
        if let Err(sensor_err) = run_l1_sensors(&options.repo_root) {
            return record_failure(&state_path, &mut retry_state, options.event, &sensor_err);
        }
    }

    if retry_state.count > 0 {
        retry_state.count = 0;
        retry_state.last_reason = None;
        let _ = save_retry_state(&state_path, &retry_state);
    }

    HookOutcome::pass()
}

fn record_failure(
    state_path: &Path,
    state: &mut RetryState,
    event: HookEvent,
    reason: &str,
) -> HookOutcome {
    state.count = state.count.saturating_add(1);
    state.last_reason = Some(reason.to_string());
    let _ = save_retry_state(state_path, state);

    let event_label = match event {
        HookEvent::PreToolUse => "pre-tool-use",
        HookEvent::PostToolUse => "post-tool-use",
        HookEvent::Stop => "stop",
        HookEvent::ResetRetries => "reset-retries",
    };

    let scram_suffix = if state.count >= state.max_retries {
        " | SCRAM: max retry budget reached; escalate to Director."
    } else {
        ""
    };

    HookOutcome::block(format!(
        "[mki-hook:{event_label}] BLOCKED (retry {}/{}): {reason}{scram_suffix}",
        state.count, state.max_retries
    ))
}

fn load_retry_state(path: &Path) -> Result<RetryState, String> {
    if !path.exists() {
        return Ok(RetryState::default());
    }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

fn save_retry_state(path: &Path, state: &RetryState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(path, body).map_err(|e| e.to_string())
}

fn collect_git_changed_paths(repo_root: &Path) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    paths.extend(run_git_lines(repo_root, &["diff", "--name-only"])?);
    paths.extend(run_git_lines(
        repo_root,
        &["diff", "--cached", "--name-only"],
    )?);

    let has_head = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(repo_root)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if has_head {
        paths.extend(run_git_lines(
            repo_root,
            &["ls-files", "--others", "--exclude-standard"],
        )?);
    }

    Ok(paths)
}

fn run_git_lines(repo_root: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("unable to spawn git: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {:?} failed: {}", args, stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect())
}

fn run_l1_sensors(repo_root: &Path) -> Result<(), String> {
    if repo_root.join("Cargo.toml").exists() {
        run_sensor(
            repo_root,
            "cargo",
            &["clippy", "--all-targets", "--", "-D", "warnings"],
            "cargo clippy",
        )?;
    }

    if repo_root.join("package.json").exists() {
        let pnpm = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };
        run_sensor(repo_root, pnpm, &["lint"], "pnpm lint")?;
        run_sensor(repo_root, pnpm, &["typecheck"], "pnpm typecheck")?;
    }

    Ok(())
}

fn run_sensor(repo_root: &Path, program: &str, args: &[&str], label: &str) -> Result<(), String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("sensor '{label}' failed to start ({program}): {e}"))?;

    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = if !stderr.trim().is_empty() {
        stderr.trim()
    } else {
        stdout.trim()
    };
    let excerpt: String = combined.lines().take(8).collect::<Vec<_>>().join(" | ");
    Err(format!("L1 sensor '{label}' failed: {excerpt}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_args_accepts_known_events() {
        let opts = parse_args(["stop", "--no-sensors"], PathBuf::from(".")).unwrap();
        assert_eq!(opts.event, HookEvent::Stop);
        assert!(!opts.run_sensors);
    }

    #[test]
    fn parse_args_rejects_unknown_event() {
        let err = parse_args(["bogus"], PathBuf::from(".")).unwrap_err();
        assert!(err.contains("unknown hook event"));
    }

    #[test]
    fn retry_counter_increments_and_triggers_scram_at_three() {
        let temp_dir = std::env::temp_dir().join(format!("mki-hook-test-{}", std::process::id()));
        let state_path = temp_dir.join(RETRY_STATE_REL_PATH);
        let mut state = RetryState::default();

        let o1 = record_failure(&state_path, &mut state, HookEvent::Stop, "lint fail");
        assert_eq!(o1.exit_code, EXIT_BLOCK);
        assert!(o1.diagnostic.unwrap().contains("retry 1/3"));

        let o2 = record_failure(&state_path, &mut state, HookEvent::Stop, "lint fail");
        assert_eq!(o2.exit_code, EXIT_BLOCK);
        assert!(o2.diagnostic.unwrap().contains("retry 2/3"));

        let o3 = record_failure(&state_path, &mut state, HookEvent::Stop, "lint fail");
        assert_eq!(o3.exit_code, EXIT_BLOCK);
        let msg3 = o3.diagnostic.unwrap();
        assert!(msg3.contains("retry 3/3"));
        assert!(msg3.contains("SCRAM"));

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
