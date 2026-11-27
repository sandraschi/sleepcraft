# SleepCraft

**Pure-Rust, local-first offline NREM/REM agent memory consolidation engine, REM taint firewall, Hypnogram studio, and Morning Dream Digest.**

Part of the **Sovereign Craft Suite / Agent Control Plane Quartet** (alongside `AuditCraft`, `SanctuaryCraft`, and `SpringboardCraft`).

---

## Why SleepCraft?

Long-running AI agents suffer from **proactive interference** (stale or contradictory facts poisoning recall) and unmanaged memory bloat. Drawing on Complementary Learning Systems (CLS), Letta's Sleep-Time Compute, Google Research's SLEEP framework, and SCM (Sleep-Consolidated Memory), SleepCraft runs a structured offline sleep cycle -- triggered at 02:00 AM by `SpringboardCraft`, audited by `AuditCraft`, and backed by `SanctuaryCraft`:

1. **`N1Triage` (0 LLM tokens):** Expire TTLs, exact-hash dedup, and **quarantine `untrusted_external` / `remote_peer` memories** behind the REM Taint Firewall.
2. **`N2Spindles`:** Detect contradictory episode pairs and compute pre-sleep memory entropy.
3. **`N3SlowWaveNrem`:** Synaptic pruning & consolidation -- stage `prune`, `merge_conflict`, and `semantic_promote` proposals.
4. **`RemDreaming`:** Associative cross-linking over *clean, non-tainted* memories -- stage cross-repo `rem_insight` and `rsi_candidate` proposals.
5. **`AwakeningGate`:** Deterministic safety & integrity check before presenting the **Morning Dream Digest** for human approval (blocked from autonomous MCP self-approval).

---

## Feature Matrix (Implementation Honesty Standard)

| Feature | Status | Notes |
|---|---|---|
| 5-stage biological sleep state machine (`N1 -> N2 -> N3 -> REM -> Awakening`) | `Implemented` | `sleepcraft-core::engine` |
| REM Taint Firewall (quarantines `untrusted_external` & `remote_peer` before REM) | `Implemented` | Verified by unit tests |
| Morning Dream Digest human-only approval queue | `Implemented` | Blocked over MCP (`sleep_decide_proposal`) |
| Atomic SQLite `VACUUM INTO` `backup_snapshot` (LifeboatCraft) | `Implemented` | CLI + MCP + GUI |
| Bundled `skills/sleepcraft-workflow/SKILL.md` MCP resources + CLI export | `Implemented` | `skill://sleepcraft-workflow/SKILL.md` |
| Native `egui 0.37` Hypnogram Studio + 9 trade-dress skins + AI Chat Dock (`Ctrl+J`) | `Implemented` | Bookend menu, hideable left/right sidebars, `--smoke` |
| Live multi-store Ollama N3/REM runner + `SanctuaryCraft`/`AuditCraft` RPC bridge | `Planned` | v0.2.0 |

---

## Quick Start

```powershell
# Launch native Hypnogram & Morning Dream Digest workstation
.\start.ps1

# Headless CI smoke (app + CLI on throwaway DB)
.\start.ps1 -Smoke

# Seed a full 02:00 AM demo sleep cycle and inspect the Morning Dream Digest
cargo run -p sleepcraft-mcp -- demo --json
cargo run -p sleepcraft-mcp -- digest --json

# Run as an MCP 2026-07-28 stdio server
cargo run -p sleepcraft-mcp -- mcp
```

## License
Dual-licensed under **MIT OR Apache-2.0** ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). See [NOTICE](NOTICE) and [ATTRIBUTION.md](ATTRIBUTION.md).
