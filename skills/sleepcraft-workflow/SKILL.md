---
name: sleepcraft-workflow
description: Use when running offline NREM/REM agent memory consolidation cycles, inspecting hypnograms and entropy deltas, or reviewing Morning Dream Digest proposals.
---

# SleepCraft Workflow Skill

SleepCraft orchestrates biological N1/N2/N3/REM sleep cycles across agent memories with a strict REM Taint Firewall and human-gated Morning Dream Digest.

## Core Tools
- `sleep_run_cycle`: Execute a 5-stage sleep cycle (`N1Triage -> N2Spindles -> N3SlowWaveNrem -> RemDreaming -> AwakeningGate`) over a batch of episodes, quarantining tainted entries before REM.
- `sleep_list_cycles`: List recent sleep cycles with pre/post entropy and quarantined counts.
- `sleep_get_hypnogram`: Return per-stage hypnogram transitions and durations for a `cycle_id`.
- `sleep_get_digest`: List pending, approved, and rejected Morning Dream Digest proposals.
- `sleep_status`: Return aggregate cycle, proposal, and quarantine counts.
- `sleep_backup_snapshot`: Export an atomic SQLite `VACUUM INTO` snapshot for LifeboatCraft.
- `sleep_seed_demo`: Idempotently seed a full 02:00 AM Goliath demo sleep cycle.
- `sleep_skill_read`: Read bundled SleepCraft skills from inside the binary.

Note: `sleep_decide_proposal` (approving/applying Morning Dream Digest proposals) is strictly human-only (CLI/GUI) and blocked over MCP.
