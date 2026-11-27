# SleepCraft Help & Operator Manual

## 1. Get Started
1. **Launch:** Run `.\start.ps1` (or `mcp-central-docs\starts\sleepcraft-start.bat`).
2. **Seed Demo Sleep Cycle:** Click **Seed Demo** to simulate a 02:00 AM Goliath sleep cycle (`N1 -> N2 -> N3 -> REM -> AwakeningGate`) with 1 quarantined tainted snippet, 2 N3 pruning/conflict proposals, and 2 REM cross-repo insights.
3. **Inspect the Hypnogram:** View the painted stage-depth bars (Wake / N1 / N2 / N3 / REM) and before/after entropy reduction in **Hypnogram & Cycles**.
4. **Review the Morning Dream Digest:** Open **Morning Dream Digest** in the left sidebar and click **Approve (Human)** or **Reject** on each staged prune, merge, or REM insight.
5. **Take an Atomic Backup:** Use `File -> Export Atomic WAL Snapshot...` (or `sleepcraft-mcp backup <path>`) for LifeboatCraft.

## 2. Functions
- **5-Stage Sleep Engine:** Deterministic `N1Triage -> N2Spindles -> N3SlowWaveNrem -> RemDreaming -> AwakeningGate` pipeline.
- **REM Taint Firewall:** Structurally prevents `untrusted_external` and `remote_peer` inputs from entering REM dreaming.
- **Morning Dream Digest:** Human-in-the-loop approval queue for every proposed prune, merge, or insight.
- **Full Craft Workstation UI:** 9 trade-dress skins, Bookend menu bar + 10-item Help Center, hideable left/right sidebars, local-first AI Chat Dock (`Ctrl+J`), and LLM Settings.

## 3. Usage (GUI, CLI & MCP)
- **GUI:** `.\start.ps1` or `.\start.ps1 -Smoke`.
- **CLI (`--json`):** `sleepcraft-mcp demo|run-cycle|cycles|hypnogram|digest|decide|status|backup|skills|mcp`.
- **MCP `2026-07-28` Stdio:** `sleepcraft-mcp mcp` (9 tools + `skill://sleepcraft-workflow/SKILL.md` resource).

## 4. Tips & Tricks
- Press **`Ctrl+K`** for Command Palette, **`Ctrl+J`** for the right AI Chat / Metadata dock, **`Ctrl+B`** to toggle the horizontal tab bar, and **`Ctrl + Mouse Wheel`** to zoom.
- Wire `sleepcraft-mcp run-cycle --json` as a `0 2 * * *` trigger inside `SpringboardCraft` for 0W-idle nightly consolidation.

## 5. Common Pitfalls & Safety
- **Never let tainted web text enter REM:** SleepCraft quarantines `untrusted_external` and `remote_peer` episodes in N1 before N3/REM ever see them.
- **Never raw-copy `sleepcraft.db` while active:** Use `sleepcraft-mcp backup <dest>` (`VACUUM INTO`) or VSS-consistent LifeboatCraft snapshots.

## 6. Planned Extensions
- v0.2: Live multi-store adapters pulling episodic windows from `SanctuaryCraft` and `AuditCraft` and running local Ollama N3/REM synthesis.

## 7. Other Crafts
| Craft App | Relationship |
|---|---|
| `SanctuaryCraft` | Supplies episodic memories and executes human-approved `redact` / `promote` proposals. |
| `SpringboardCraft` | Owns the `0 2 * * *` wake-up trigger, budget ceiling, and global master kill switch. |
| `AuditCraft` | Logs every sleep stage as a causal waterfall and guards against overnight retry loops. |
| `RSICraft` | Receives approved `rsi_candidate` tasks discovered during REM dreaming. |
| `LifeboatCraft` | Backs up SleepCraft's SQLite WAL database via `VACUUM INTO` / VSS snapshots. |
