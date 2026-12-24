use std::env;
use std::process::ExitCode;

use mkid::{health_ping, serve_stub_ipc, DEFAULT_IPC_ADDR};

fn main() -> ExitCode {
    let command = env::args().nth(1).unwrap_or_else(|| "status".to_string());

    match command.as_str() {
        "status" | "health" => {
            let status = health_ping();
            match serde_json::to_string_pretty(&status) {
                Ok(json) => {
                    println!("{json}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("[mkid] failed to serialize health status: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let addr = env::args()
                .nth(2)
                .unwrap_or_else(|| DEFAULT_IPC_ADDR.to_string());
            eprintln!("[mkid] stub IPC listening on {addr}");
            if let Err(err) = serve_stub_ipc(&addr, None) {
                eprintln!("[mkid] server error: {err}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("[mkid] unknown command '{other}'; expected status, health, or serve");
            ExitCode::FAILURE
        }
    }
}
