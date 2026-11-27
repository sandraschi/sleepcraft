# Changelog

All notable changes to SleepCraft are documented in this file.

## [Unreleased]

### Changed
- Deepened `HELP.md` into a 10-section operator manual with full CLI reference, MCP probe guide, trade-dress guide, troubleshooting matrix, and FAQ.

## [0.1.0-alpha.1] - 2026-11-27

### Added
- Initial 3-crate Pure-Rust ArtCraft workspace (`sleepcraft-core`, `sleepcraft-mcp`, `sleepcraft-app`).
- Explicit biological sleep-stage state machine (`N1Triage -> N2Spindles -> N3SlowWaveNrem -> RemDreaming -> AwakeningGate`) backed by SQLite `WAL`.
- REM Taint Firewall quarantining `untrusted_external` and `remote_peer` memories before REM associative dreaming.
- Before/after memory entropy tracking and human-gated Morning Dream Digest (`prune`, `merge_conflict`, `semantic_promote`, `rem_insight`, `rsi_candidate`).
- Atomic `VACUUM INTO` `backup_snapshot` for LifeboatCraft consistency.
- Bundled `skills/sleepcraft-workflow/SKILL.md` served via MCP `resources/list` + `resources/read` (`skill://`) + `sleep_skill_read`.
- Full Craft Workstation `egui 0.37` Hypnogram Studio: 9 trade-dress skins, Bookend menu bar + 10-item Help Center, hideable left/right sidebars, local-first AI Chat Dock (`Ctrl+J`), and vendored `start.ps1` + `mcp-central-docs/starts/sleepcraft-start.bat`.
