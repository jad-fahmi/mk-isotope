# Plan 001: Phase 1 Foundation — Deterministic Core & Walking Skeleton

**Status:** COMPLETED (Phase 1 Verified & Sabotage-Tested)  
**Scope:** Monorepo scaffold, portable repo contract, `mki-core`, `mki-hook`, `mkid` stub, `mki` CLI, Tauri v2 walking skeleton, and Sabotage Verification Test.  
**Non-Goals:** No PTY hosting, no agent adapters/LLM calls, no Domain Packs, no OS sandboxing/OAuth proxy, no full UI screens.

---

## 1. Environment Audit (Windows 11 / PowerShell 5.1)

| Check | Status | Details |
| :--- | :--- | :--- |
| OS / Shell | OK | `Windows NT 10.0.26300.0`, PowerShell `5.1.26100.10248` |
| Git / Repo | OK | `git 2.51.2.windows.1`, branch `main` (0 commits), remote `origin` set; existing untracked [ui-spec.md](../ui-spec.md) |
| Node / pnpm | OK | `node v24.14.0`, `npm 11.9.0`, `pnpm 10.34.9`, `winget` available |
| WebView2 | OK | Runtime `159.0.4402.78` installed |
| Rust Toolchain | **MISSING** | `rustup`, `rustc`, `cargo` not installed (`~/.cargo/bin` absent) |
| MSVC C++ Tools | **MISSING** | VS 2022 Community present without `VC\Tools\MSVC` or Windows SDK (`msys64/ucrt64` gcc present, but Tauri v2 on Windows requires MSVC `x86_64-pc-windows-msvc`) |

**Step 2 Pre-Flight Action (upon approval):** Install VS C++ Build Tools (`Microsoft.VisualStudio.Workload.VCTools` + Windows SDK) and `rustup` (`stable-x86_64-pc-windows-msvc`, `clippy`, `rustfmt`) via `winget` (or proceed after user installs them).

---

## 2. Exact Files to Create

**Portable Repo Contract & Docs**
- `AGENTS.md` (≤100 lines: command index, pointers to `ARCHITECTURE.md` and `docs/plans/active/`, zero prose/trees)
- `CLAUDE.md` (imports `@AGENTS.md`)
- `ARCHITECTURE.md` (unidirectional dependency DAG, module ownership, canonical invariants)
- `.agents/state/board.json` (schema-valid task board with Phase 1 & Phase 2 tickets)
- `.agents/rules/rust-core.md` (`crates/**`), `.agents/rules/desktop-ui.md` (`apps/desktop/**`, referencing `docs/plans/ui-spec.md`)
- `.claude/settings.json` (hard deny rules for protected paths, `.env*`, destructive git; `PostToolUse` & `Stop` wired to `mki-hook`)
- `tests/acceptance-hidden/.gitkeep`
- `docs/QUALITY_SCORE.md` (baseline quality metrics template)
- `.gitignore`

**Rust Workspace**
- `Cargo.toml` (workspace members, shared dependencies, workspace Clippy lints), `clippy.toml`, `rustfmt.toml`
- `crates/mki-core/{Cargo.toml,src/lib.rs}` — Pure domain schemas (`RiskTier` 0–3, `WorktreeBay` 1–3, `TaskBoard`/`TaskTicket`, `EvidencePacket`, `TcpacTelemetry`, `HealthStatus`); zero I/O or UI deps.
- `crates/mki-hook/{Cargo.toml,src/main.rs,src/lib.rs}` — Cross-platform compiled hook CLI (`pre-tool-use`, `post-tool-use`, `stop`): inspects staged/unstaged `git diff --name-only` for protected-path tampering (`.agents/hooks/`, `.claude/settings.json`, `tests/acceptance-hidden/`, `.oxlintrc.json`, `tools/oxlint/`, `clippy.toml`, `rustfmt.toml`), runs configured L1 sensors, enforces max-3 retry counter (`.agents/state/hook-retries.json`), emits concise `stderr`, exits strictly **code 2** on failure (never 1).
- `crates/mkid/{Cargo.toml,src/lib.rs,src/main.rs}` — Stub daemon library + binary with local IPC health/status protocol (`HealthPing`/`HealthResponse` over loopback JSON-RPC stub; placeholder for Session 2).
- `apps/cli/{Cargo.toml,src/main.rs}` — `mki` binary: `mki check` (unified fast L1 sensors) and `mki doctor` (toolchain + repo contract verification).

**TypeScript Workspace & Tauri v2 Walking Skeleton**
- `package.json`, `pnpm-workspace.yaml`, `tsconfig.base.json`, `.oxlintrc.json`, `tools/oxlint/mki-anti-slop.mjs`
- `apps/desktop/{package.json,tsconfig.json,vite.config.ts,vitest.config.ts,index.html}`
- `apps/desktop/src/{main.tsx,App.tsx,styles/tokens.css,ipc/health.ts,ipc/health.test.ts}` — Flat industrial telemetry skeleton using `docs/plans/ui-spec.md` tokens, calling Rust `health_ping` IPC command.
- `apps/desktop/src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json,icons/icon.png,src/main.rs,src/lib.rs}` — Minimal Tauri v2 backend exposing `health_ping` via `mkid` & `mki-core`.

---

## 3. Crate & Layer Dependency Graph (Strictly Unidirectional)

```text
apps/desktop (UI -> src/ipc/*) ──IPC──▶ apps/desktop/src-tauri ──┐
                                                                 ├──▶ crates/mkid ──▶ crates/mki-core
apps/cli (mki) ──────────────────────────────────────────────────┘
crates/mki-hook ────────────────────────────────────────────────────────────────────▶ crates/mki-core
```

- Zero reverse edges (`mki-core` depends only on `serde` + `serde_json`).
- `apps/desktop/src/**` components may import Tauri APIs **only** through `apps/desktop/src/ipc/**` (enforced by Oxlint `no-restricted-imports`).

---

## 4. Static Guardrail Rules (Clippy & Oxlint)

- **Rust (`Cargo.toml` `[workspace.lints.clippy]` + `clippy.toml`):**
  - `unwrap_used = "deny"`, `expect_used = "deny"`, `panic = "deny"`, `todo = "deny"`
  - `clippy.toml`: `allow-unwrap-in-tests = true`, `allow-expect-in-tests = true`
  - Executed via `cargo clippy --all-targets -- -D warnings`.
- **TypeScript (`.oxlintrc.json` + `tools/oxlint/mki-anti-slop.mjs`):**
  - `typescript/no-explicit-any: "error"`, `typescript/ban-ts-comment: "error"`
  - `no-restricted-imports: "error"` (blocks `@tauri-apps/*` outside `src/ipc/**`, blocks cross-app imports)
  - `mki/no-double-assertion: "error"` (bans `as unknown as` / casts through `unknown`)
  - `mki/no-unknown-boundaries: "error"` (bans `unknown` in function parameters and return types)
  - `mki/no-routine-comments: "error"` (bans all comments except `// SAFETY:` and `// INVARIANT:`)
  - `tsconfig.base.json`: `strict: true`, `noUncheckedIndexedAccess: true`, `exactOptionalPropertyTypes: true`, `noImplicitReturns: true`.

---

## 5. Executable Pass Criteria

1. **L1 Sensors Green:** `cargo test`, `cargo clippy --all-targets -- -D warnings`, `pnpm lint`, `pnpm typecheck`, `pnpm test`, `cargo run -p mki-cli -- doctor`, and `cargo run -p mki-cli -- check` all exit `0`.
2. **Walking Skeleton Compiles:** `pnpm --filter @mki/desktop build` and `cargo build -p mki-desktop` succeed cleanly.
3. **Sabotage Verification Test (injected, verified, then cleanly reverted):**
   - TS `as unknown as` injection → `pnpm lint` fails (non-zero) reporting `mki/no-double-assertion`.
   - Rust `.unwrap()` injection in `crates/mki-core` → `cargo clippy --all-targets -- -D warnings` fails reporting `clippy::unwrap_used`.
   - Simulated edit to `.claude/settings.json` → `mki-hook stop` exits strictly with **code `2`** and actionable `stderr`.
4. **Clean Tree:** After reverting sabotage, `git status` shows only intended Phase 1 files ready for commit.
