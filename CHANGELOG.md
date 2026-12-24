# Changelog

All notable changes to MK-Isotope are documented in this file.

## [0.1.0] - 2026-12-24

### Added
- **Portable Repo Contract:** `AGENTS.md`, `CLAUDE.md`, `ARCHITECTURE.md`, `.agents/state/board.json`, path-scoped `.agents/rules/`, `.claude/settings.json`, `tests/acceptance-hidden/`, `docs/QUALITY_SCORE.md`, and `docs/plans/active/001-foundation.md`.
- **Rust Workspace:**
  - `crates/mki-core`: Pure domain types (`RiskTier`, `WorktreeBay`, `TaskBoard`, `EvidencePacket`, `TcpacTelemetry`, `HealthStatus`) and cross-platform protected-path validation.
  - `crates/mki-hook`: Compiled cross-platform hook CLI (`pre-tool-use`, `post-tool-use`, `stop`, `reset-retries`) with protected-path git diff tamper detection, L1 sensor runner, max-3 retry counter, and strict exit-code-2 enforcement.
  - `crates/mkid`: Stub daemon library and binary with local loopback IPC health check.
  - `apps/cli`: `mki` CLI (`doctor`, `check`, `status`).
- **Desktop Walking Skeleton:** Tauri v2 + React + strict TypeScript + Vite + Tailwind CSS v4 shell implementing `docs/plans/ui-spec.md` design tokens and `health_ping` Rust IPC command.
- **Static Guardrails:** Workspace Clippy lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unsafe_code` denied) and Oxlint `mki-anti-slop` custom rules (`no-double-assertion`, `no-unknown-boundaries`, `no-routine-comments`, `no-restricted-imports`).
- **Sabotage Verification:** Verified live blocking of TS `as unknown as`, Rust `.unwrap()`, and `.claude/settings.json` tampering (exit code `2`).
