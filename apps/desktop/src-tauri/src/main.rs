#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(err) = mki_desktop_lib::run() {
        eprintln!("[mki-desktop] fatal runtime error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
