---
paths:
  - "crates/**"
  - "apps/cli/**"
  - "apps/desktop/src-tauri/**"
---

# Rust Core & Daemon Rules

1. **Workspace Lints:** Every crate must inherit `[lints] workspace = true`. Never use `.unwrap()`, `.expect()`, `panic!()`, or `todo!()` outside `#[cfg(test)]`.
2. **Purity of `mki-core`:** Keep `crates/mki-core` free of filesystem I/O, subprocess execution, networking, async runtimes, and UI crates.
3. **Unidirectional Dependencies:** Follow `ARCHITECTURE.md`. `mki-hook` depends only on `mki-core`. `mkid` depends only on `mki-core`.
4. **Cross-Platform Paths:** Never assume POSIX shells or `/`-only path separators. Normalize paths when matching protected prefixes.
5. **Hook Exit Contract:** `crates/mki-hook` must exit `0` on pass and strictly `2` on policy, tamper, sensor, or retry failure—never exit `1`.
6. **Error Handling:** Return typed errors with actionable context; emit concise diagnostics to `stderr` in binaries.
