# MK-Isotope

Local-first **Deterministic Agentic Control Plane** and background runtime daemon (`mkid`) that isolates, verifies, and governs external coding agents (Claude Code, Codex, Antigravity) across Unity 6, Web, and Mobile repositories.

## What MK-Isotope Is (and Is Not)

- **Not an IDE**, **not a Kanban/PM database**, and **not a custom LLM chat loop**.
- Wraps native coding agent CLIs at the boundary with Git worktree bays, compiled exit-code-2 lifecycle hooks, hidden acceptance oracles, and structured Evidence Packets.
- **Zero proprietary state lock-in:** every managed repository remains 100% portable plain Git files.

## Architecture

Dependency edges are strictly unidirectional (see [ARCHITECTURE.md](ARCHITECTURE.md)):

```text
apps/desktop (React UI -> src/ipc/*)
        │ Tauri IPC
        ▼
apps/desktop/src-tauri ──────┐
                             ├──▶ crates/mkid ──▶ crates/mki-core
apps/cli (mki) ──────────────┘

crates/mki-hook ────────────────────────────────▶ crates/mki-core
```

| Component | Path | Role |
| :--- | :--- | :--- |
| `mki-core` | `crates/mki-core` | Pure domain schemas (`RiskTier`, `WorktreeBay`, `TaskBoard`, `EvidencePacket`, `TcpacTelemetry`, `HealthStatus`); zero I/O or UI dependencies |
| `mki-hook` | `crates/mki-hook` | Compiled cross-platform hook binary (`pre-tool-use`, `post-tool-use`, `stop`) enforcing protected-path tamper detection, L1 sensors, max-3 retry budget, and strict **exit code 2** on failure |
| `mkid` | `crates/mkid` | Background runtime daemon and local IPC health protocol (Phase 1 stub) |
| `mki` | `apps/cli` | Developer and agent CLI (`mki doctor`, `mki check`, `mki status`) |
| `@mki/desktop` | `apps/desktop` | Tauri v2 + React + strict TypeScript + Tailwind CSS v4 control-plane shell |

## Prerequisites

- **Rust** stable toolchain (`rustc`, `cargo`, `clippy`, `rustfmt`)
  - Windows requires Visual Studio Build Tools (`Desktop development with C++` + Windows SDK) and WebView2 Runtime.
- **Node.js** `>= 22` and **pnpm** `>= 10`
- **Git**

## Quick Start

```bash
# 1. Install JavaScript workspace dependencies
pnpm install

# 2. Install the compiled cross-platform hook CLI on PATH
cargo install --path crates/mki-hook --force

# 3. Verify toolchain and portable repo governance contract
cargo run -p mki-cli -- doctor

# 4. Run all unified L1 sensors (Rust tests, Clippy, Oxlint, tsc, Vitest)
cargo run -p mki-cli -- check

# 5. Build the desktop walking skeleton
pnpm --filter @mki/desktop build
cargo build -p mki-desktop
```

## Guardrails & Verification

- **Rust (`Cargo.toml` + `clippy.toml`):** Workspace lints deny `unsafe_code`, `unwrap_used`, `expect_used` (outside tests), `panic`, and `todo`.
- **TypeScript (`.oxlintrc.json` + `tools/oxlint/mki-anti-slop.mjs`):** Denies `any`, `as unknown as`, `unknown` function boundaries, `@ts-*` suppressions, cross-layer imports, and routine comments (only `// SAFETY:` and `// INVARIANT:` allowed).
- **Protected Control Surface:** `mki-hook` blocks modifications to `.agents/hooks/`, `.claude/settings.json`, `tests/acceptance-hidden/`, `.oxlintrc.json`, `tools/oxlint/`, `clippy.toml`, and `rustfmt.toml` with exit code `2`.

## Canonical Docs

- [AGENTS.md](AGENTS.md) — Agent command index (imported by [CLAUDE.md](CLAUDE.md))
- [ARCHITECTURE.md](ARCHITECTURE.md) — Crate dependency DAG and invariants
- [docs/plans/active/001-foundation.md](docs/plans/active/001-foundation.md) — Phase 1 execution plan
- [docs/plans/ui-spec.md](docs/plans/ui-spec.md) — Desktop visual design tokens and anti-slop UI constraints
- [docs/QUALITY_SCORE.md](docs/QUALITY_SCORE.md) — L1 sensor and sabotage verification baseline
- [.agents/state/board.json](.agents/state/board.json) — Schema-validated task board

## Contributing, Security & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for workflow and verification requirements.
- See [SECURITY.md](SECURITY.md) for security boundaries and vulnerability reporting.
- Licensed under the [MIT License](LICENSE).
