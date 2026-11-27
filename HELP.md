# SleepCraft Help and Operator Manual

## 1. Get Started

1. **Launch:** Run `.\start.ps1` (or `mcp-central-docs\starts\sleepcraft-start.bat`). First run creates the SQLite WAL store under `%LOCALAPPDATA%\SleepCraft\`.
2. **Seed Demo Sleep Cycle:** Click **Seed Demo**. This simulates a 02:00 AM Goliath cycle (`N1 -> N2 -> N3 -> REM -> AwakeningGate`) with 1 quarantined tainted snippet, 2 N3 pruning or conflict proposals, and 2 REM cross-repo insights.
3. **Inspect the Hypnogram:** Open **Hypnogram and Cycles**. Stage-depth bars show Wake, N1, N2, N3, and REM segments plus before and after entropy. Select a `cycle_id` to load its stages.
4. **Review the Morning Dream Digest:** Open **Morning Dream Digest** in the left sidebar. Each staged prune, merge, or REM insight needs an explicit **Approve (Human)** or **Reject**. Autonomous MCP approval is blocked.
5. **Take an Atomic Backup:** Use `File -> Export Atomic WAL Snapshot...` (or `sleepcraft-mcp backup <path>`) for a LifeboatCraft-safe snapshot.

## 2. Functions

| Function | Where | Notes |
|---|---|---|
| 5-stage sleep state machine | `sleepcraft-core::engine` | Deterministic `N1Triage -> N2Spindles -> N3SlowWaveNrem -> RemDreaming -> AwakeningGate` |
| REM taint firewall | N1/N2 quarantine | `untrusted_external` and `remote_peer` episodes never enter `RemDreaming` |
| Contradiction detection | N2 spindles | Flags conflicting episode pairs and records pre-sleep entropy |
| Synaptic pruning and consolidation | N3 proposals | Stages `prune`, `merge_conflict`, and `semantic_promote` proposals for human review |
| Associative REM dreaming | REM over clean memories only | Stages `rem_insight` and `rsi_candidate` cross-repo links |
| Morning Dream Digest gate | `AwakeningGate` | Deterministic safety check; every proposal needs human approve or reject |
| Trade-dress workstation | `sleepcraft-app` | 9 skins, 7 backdrops, Sun/Moon toggle, skin cycler, hideable sidebars, AI Chat dock |

## 3. Usage

### GUI

- `.\start.ps1` for incremental build and run.
- `.\start.ps1 -Smoke` for headless CI check (exits 0).
- Tabs: Hypnogram and Cycles, Morning Dream Digest, LLM Settings.
- Right sidebar: **AI Chat (Ctrl+J)** and **Metadata** tabs.

### CLI (`--json` global flag for machine output)

| Command | Example | What it does |
|---|---|---|
| `mcp` | `sleepcraft-mcp mcp` | Starts MCP 2026-07-28 JSON-RPC stdio server; stdout pure JSON-RPC, logs on stderr |
| `demo` | `sleepcraft-mcp demo --json` | Seeds a 02:00 AM demo cycle with taint quarantine and REM insights |
| `run-cycle` | `sleepcraft-mcp run-cycle --json` | Runs one full offline consolidation cycle |
| `cycles` | `sleepcraft-mcp cycles --limit 20 --json` | Lists recent sleep cycles |
| `hypnogram` | `sleepcraft-mcp hypnogram --cycle-id <id> --json` | Shows stage bars for a cycle |
| `digest` | `sleepcraft-mcp digest --limit 100 --json` | Shows Morning Dream Digest proposals |
| `decide` | `sleepcraft-mcp decide --proposal-id <id> --approve --json` | Human-only approval or rejection (blocked over MCP) |
| `status` | `sleepcraft-mcp status --json` | Shows aggregate store status |
| `backup` | `sleepcraft-mcp backup C:\Backups\sleep-snap.db --json` | Atomic `VACUUM INTO` snapshot |
| `skills` | `sleepcraft-mcp skills list --json` | Inspects bundled Agent Skills (`skill://sleepcraft-workflow/SKILL.md`) |

### MCP 2026-07-28 stdio

- Launch: `sleepcraft-mcp mcp` (9 tools plus skill resource).
- Probe: `initialize` then `tools/list` then `tools/call`. Use `tools/list` as source of truth.
- `sleep_decide_proposal` over MCP is blocked by design; use the GUI Digest queue or human CLI.

## 4. Trade Dress (standard across Sovereign Craft Suite)

9 studio skins (DJCraft presets): Battle Console, Club Dark, Midnight Booth, Carbon Deck, Shocking Pink Club, Synthwave Outrun, Star Trek LCARS, Baroque Velvet and Gold, Daylight Studio (high-contrast light).

7 procedural backdrops: Solid, Brushed Metal, Carbon Weave, Sparkle Club, Starfield Warp, Baroque Gold Damask, Robot Circuit and Gears. Each skin has a recommended backdrop; you can override in Settings.

Card borders: `decorated_card` frames with Clean, Ornate Double Border, LCARS Bracket, and Neon Glow styles. Quarantined taint rows use danger borders; approved insights use ok borders.

Controls:

- Top tab bar: `Skin: <name>` button cycles all 9. `Light` / `Dark` button toggles Daylight Studio vs your last dark skin.
- Settings tab lists all 9 skins and all 7 backdrops as clickable swatches.
- `Ctrl + Mouse Wheel` zooms every window.
- Hideable left navigation sidebar, hideable right AI Chat and Metadata sidebar, hideable tab bar (`Ctrl+B`).

## 5. Tips and Tricks

| Shortcut | Action |
|---|---|
| `Ctrl+K` | Command Palette |
| `Ctrl+J` | Toggle right AI Chat / Metadata dock |
| `Ctrl+B` | Toggle horizontal tab bar |
| `Ctrl + Wheel` | Zoom in / out |
| `F1` | Help Center |

- Wire `sleepcraft-mcp run-cycle --json` as a `0 2 * * *` trigger inside `SpringboardCraft` for zero-watt idle nightly consolidation.
- In the AI Chat dock, click **View Prompt** to inspect the skill plus live status preprompt sent to local Ollama.
- Review entropy delta before approving N3 prunes. Large drops with many conflicts deserve a second look at the underlying episodes.
- REM insights are associative, not authoritative. Treat `rsi_candidate` rows as leads for human review, not auto-applied facts.

## 6. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| Tainted text appears in REM | Seed or import bypassed N1 quarantine | Re-run cycle; verify N1 quarantine list contains the snippet; never feed external text directly to REM |
| `decide` fails over MCP | By design human-only | Approve in GUI Digest queue or human CLI |
| Empty digest after seed | Wrong `--db` path | Confirm GUI status bar path matches CLI `--db` |
| `open db failed` | Locked or missing path | Close other writers; use a writable `--db` path |
| Hypnogram shows no stages | Unknown `cycle_id` | List `cycles` first, then pass an exact `cycle_id` to `hypnogram` |
| AI Chat endpoint unreachable | Ollama stopped | Start Ollama and select a model in LLM Settings |

## 7. Safety and Backup

- Never let tainted web text enter REM. SleepCraft quarantines `untrusted_external` and `remote_peer` episodes in N1 before N3 or REM stages run.
- Never raw-copy `sleepcraft.db` while active. Use `backup <dest>` (`VACUUM INTO`) or VSS-consistent LifeboatCraft snapshots.
- Every consolidation proposal is human-gated. Nothing is pruned, merged, or promoted without an explicit approve.
- No fake LLM fallbacks. The chat dock surfaces transport errors instead of inventing answers.

## 8. Planned Extensions

- v0.2: Live multi-store adapters pulling episodic windows from `SanctuaryCraft` and `AuditCraft` and running local Ollama N3/REM synthesis.

## 9. Other Crafts

| Craft App | Relationship |
|---|---|
| `SanctuaryCraft` | Supplies episodic memories and executes human-approved redact and promote proposals |
| `SpringboardCraft` | Owns the `0 2 * * *` wake-up trigger, budget ceiling, and global master kill switch |
| `AuditCraft` | Logs every sleep stage as a causal waterfall and guards against overnight retry loops |
| `AgTravelCraft` | REM taint firewall blocks unapproved foreign minutes from nightly dreaming |
| `RSICraft` | Receives approved `rsi_candidate` tasks discovered during REM dreaming |
| `LifeboatCraft` | Backs up the SQLite WAL database via `VACUUM INTO` / VSS snapshots |

## 10. FAQ

**Q: Does sleep delete memories automatically?**
A: No. N3 stages proposals; a human approves or rejects each one in the Morning Dream Digest.

**Q: Can REM see untrusted web text?**
A: No. The firewall quarantines `untrusted_external` and `remote_peer` rows in N1/N2.

**Q: How do I schedule nightly runs?**
A: Register `sleepcraft-mcp run-cycle --json` as an interval trigger in `SpringboardCraft`.

**Q: Does the GUI open network ports?**
A: No. The desktop studio calls core in-process with zero ports.
