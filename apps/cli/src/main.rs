use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use mki_core::TaskBoard;
use mkid::health_ping;

fn main() -> ExitCode {
    let command = env::args().nth(1).unwrap_or_else(|| "help".to_string());
    let root = match find_repo_root() {
        Ok(dir) => dir,
        Err(err) => {
            eprintln!("[mki] {err}");
            return ExitCode::FAILURE;
        }
    };

    match command.as_str() {
        "doctor" => run_doctor(&root),
        "check" => run_check(&root),
        "status" => run_status(),
        _ => {
            println!(
                "mki {} (mki-core {})",
                env!("CARGO_PKG_VERSION"),
                mki_core::VERSION
            );
            println!("usage: mki <doctor|check|status>");
            ExitCode::SUCCESS
        }
    }
}

fn find_repo_root() -> Result<PathBuf, String> {
    let mut current = env::current_dir().map_err(|e| format!("cwd error: {e}"))?;
    loop {
        if current.join("Cargo.toml").exists() && current.join("AGENTS.md").exists() {
            return Ok(current);
        }
        let Some(parent) = current.parent() else {
            return Err("unable to locate mk-isotope repo root".to_string());
        };
        current = parent.to_path_buf();
    }
}

fn run_status() -> ExitCode {
    let status = health_ping();
    match serde_json::to_string_pretty(&status) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("[mki] status encode failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_doctor(root: &Path) -> ExitCode {
    let mut failed = false;

    println!("MK-ISOTOPE DOCTOR (mki-core {})", mki_core::VERSION);
    println!("repo_root: {}", root.display());

    let pnpm = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };
    for (label, bin, args) in [
        ("git", "git", vec!["--version"]),
        ("rustc", "rustc", vec!["--version"]),
        ("cargo", "cargo", vec!["--version"]),
        ("node", "node", vec!["--version"]),
        ("pnpm", pnpm, vec!["--version"]),
    ] {
        match probe_tool(bin, &args) {
            Ok(ver) => println!("[PASS] tool:{label} -> {ver}"),
            Err(err) => {
                eprintln!("[FAIL] tool:{label} -> {err}");
                failed = true;
            }
        }
    }

    let required_files = [
        "AGENTS.md",
        "CLAUDE.md",
        "ARCHITECTURE.md",
        ".agents/state/board.json",
        ".agents/rules/rust-core.md",
        ".agents/rules/desktop-ui.md",
        ".claude/settings.json",
        "tests/acceptance-hidden/.gitkeep",
        "docs/QUALITY_SCORE.md",
        ".oxlintrc.json",
        "clippy.toml",
    ];

    for rel in required_files {
        let full = root.join(rel);
        if full.exists() {
            println!("[PASS] contract:{rel}");
        } else {
            eprintln!("[FAIL] contract:{rel} missing");
            failed = true;
        }
    }

    if let Ok(agents_md) = fs::read_to_string(root.join("AGENTS.md")) {
        let lines = agents_md.lines().count();
        if lines <= 100 {
            println!("[PASS] agents_md_lines -> {lines}/100");
        } else {
            eprintln!("[FAIL] agents_md_lines -> {lines} exceeds 100-line ceiling");
            failed = true;
        }
    }

    if let Ok(claude_md) = fs::read_to_string(root.join("CLAUDE.md")) {
        if claude_md.contains("@AGENTS.md") {
            println!("[PASS] claude_md_import -> @AGENTS.md");
        } else {
            eprintln!("[FAIL] claude_md_import -> missing @AGENTS.md");
            failed = true;
        }
    }

    match fs::read_to_string(root.join(".agents/state/board.json"))
        .map_err(|e| e.to_string())
        .and_then(|raw| serde_json::from_str::<TaskBoard>(&raw).map_err(|e| e.to_string()))
        .and_then(|board| board.validate().map(|()| board).map_err(|e| e.to_string()))
    {
        Ok(board) => println!(
            "[PASS] board_schema -> {} ({} tickets)",
            board.project,
            board.tickets.len()
        ),
        Err(err) => {
            eprintln!("[FAIL] board_schema -> {err}");
            failed = true;
        }
    }

    match fs::read_to_string(root.join(".claude/settings.json"))
        .map_err(|e| e.to_string())
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).map_err(|e| e.to_string()))
    {
        Ok(val) if val.get("permissions").is_some() && val.get("hooks").is_some() => {
            println!("[PASS] claude_settings -> valid JSON with permissions & hooks");
        }
        Ok(_) => {
            eprintln!("[FAIL] claude_settings -> missing permissions or hooks sections");
            failed = true;
        }
        Err(err) => {
            eprintln!("[FAIL] claude_settings -> {err}");
            failed = true;
        }
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn run_check(root: &Path) -> ExitCode {
    let pnpm = if cfg!(windows) { "pnpm.cmd" } else { "pnpm" };
    let checks: [(&str, &str, &[&str]); 5] = [
        ("cargo-test", "cargo", &["test"]),
        (
            "cargo-clippy",
            "cargo",
            &["clippy", "--all-targets", "--", "-D", "warnings"],
        ),
        ("pnpm-lint", pnpm, &["lint"]),
        ("pnpm-typecheck", pnpm, &["typecheck"]),
        ("pnpm-test", pnpm, &["test"]),
    ];

    for (name, program, args) in checks {
        println!("[RUN ] {name}");
        let status = Command::new(program).args(args).current_dir(root).status();

        match status {
            Ok(s) if s.success() => println!("[PASS] {name}"),
            Ok(s) => {
                eprintln!("[FAIL] {name} exited with {:?}", s.code());
                return ExitCode::FAILURE;
            }
            Err(err) => {
                eprintln!("[FAIL] {name} failed to start: {err}");
                return ExitCode::FAILURE;
            }
        }
    }

    println!("[PASS] all L1 sensors green");
    ExitCode::SUCCESS
}

fn probe_tool(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("not found ({e})"))?;

    if !output.status.success() {
        return Err(format!("exited with {:?}", output.status.code()));
    }

    let first_line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or("ok")
        .trim()
        .to_string();
    Ok(first_line)
}
