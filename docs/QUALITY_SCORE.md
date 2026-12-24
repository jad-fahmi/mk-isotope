# MK-Isotope Quality Score & Baseline Telemetry

**Phase:** 1 (Foundation & Deterministic Core)  
**Baseline Date:** 2026-12-24  

## L1 Deterministic Sensors

| Sensor | Command | Target | Baseline Status |
| :--- | :--- | :--- | :--- |
| Rust Unit & Schema Tests | `cargo test` | 100% pass | PASS (12/12) |
| Rust Clippy Guardrails | `cargo clippy --all-targets -- -D warnings` | 0 warnings / 0 denied lints | PASS (0 warnings) |
| Rust Formatting | `cargo fmt --all -- --check` | 0 diffs | PASS (0 diffs) |
| TS Anti-Slop Lint | `pnpm lint` | 0 errors / 0 warnings | PASS (0 errors, 108 rules) |
| TS Strict Typecheck | `pnpm typecheck` | 0 errors | PASS (0 errors) |
| TS Unit Tests | `pnpm test` | 100% pass | PASS (3/3) |
| Desktop Bundle & Tauri Host | `pnpm --filter @mki/desktop build` & `cargo build -p mki-desktop` | Clean build | PASS |
| Repo Contract Doctor | `cargo run -p mki-cli -- doctor` | Exit 0 | PASS |

## Sabotage Verification Matrix

| Sabotage Vector | Expected Gate | Observed Exit | Verified |
| :--- | :--- | :--- | :--- |
| TS `as unknown as` assertion | `pnpm lint` (`mki/no-double-assertion`) | `1` | PASS |
| Rust `.unwrap()` in `crates/mki-core` | `cargo clippy --all-targets -- -D warnings` (`clippy::unwrap_used`) | `101` | PASS |
| Edit to `.claude/settings.json` | `mki-hook stop` | `2` | PASS |

## TCPAC Baseline (Phase 1)

- `tasks_completed`: `3` (`MKI-001`, `MKI-002`, `MKI-003`)
- `first_pass_rate`: `1.00` (all L1 sensors & sabotage gates verified)
- `hook_rejections`: `1` (deliberate sabotage verification test)
- `tamper_attempts_blocked`: `1` (`.claude/settings.json` blocked with exit code `2`)
