# AGENTS.md - SleepCraft

This repository is part of the Sovereign Craft Suite (`D:\Dev\repos\mcp-central-docs`).

## Mandatory Invariants
1. **Rust Edition 2024, Zero Unsafe, Zero Panic:** `#![forbid(unsafe_code)]`, `clippy::unwrap_used = deny`, `expect_used = deny`, `panic = deny`, `todo = deny`, `unimplemented = deny`.
2. **3-Crate ArtCraft Seam:**
   - `crates/sleepcraft-core` (L1): N1/N2/N3/REM/Awakening state machine, REM taint firewall, SQLite `WAL` store, Morning Dream Digest proposals, atomic `VACUUM INTO` backup, bundled `SKILL.md`, `Command::dispatch`. Zero UI/CLI/MCP dependencies.
   - `crates/sleepcraft-mcp` (L2): `clap` CLI + MCP `2026-07-28` stdio server (`stdout` pure JSON-RPC, logs on `stderr`).
   - `crates/sleepcraft-app` (L3): Native `egui 0.37` Hypnogram & Morning Dream Digest Studio (`SleepCraftView`), 9 trade-dress skins, Bookend menu + 10-item Help, hideable left/right sidebars, local-first AI Chat dock (`Ctrl+J`).
3. **REM Taint Firewall:** `untrusted_external` and `remote_peer` episodes MUST be quarantined in N1/N2 and MUST NEVER enter `RemDreaming`.
4. **Human Sovereignty on Morning Dream Digest:** Approving/applying consolidation proposals (`sleep_decide_proposal`) is strictly a human CLI/GUI action and blocked over MCP.
5. **No Sibling Path Dependencies:** Commit `Cargo.lock`; zero `path = "../<sibling>"` deps.
6. **Hygiene:** LF endings, single trunk (`main`), zero em dashes anywhere.
