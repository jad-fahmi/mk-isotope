use std::env;
use std::process::ExitCode;

use mki_hook::{execute_hook, parse_args, EXIT_BLOCK, EXIT_PASS};

fn main() -> ExitCode {
    let cwd = match env::current_dir() {
        Ok(dir) => dir,
        Err(err) => {
            eprintln!("[mki-hook] unable to determine working directory: {err}");
            return ExitCode::from(u8::try_from(EXIT_BLOCK).unwrap_or(2));
        }
    };

    let options = match parse_args(env::args().skip(1), cwd) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("[mki-hook] {err}");
            return ExitCode::from(u8::try_from(EXIT_BLOCK).unwrap_or(2));
        }
    };

    let outcome = execute_hook(&options);
    if let Some(message) = outcome.diagnostic {
        eprintln!("{message}");
    }

    if outcome.exit_code == EXIT_PASS {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(u8::try_from(EXIT_BLOCK).unwrap_or(2))
    }
}
