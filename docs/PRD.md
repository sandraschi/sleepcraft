---
title: "PRD: SleepCraft"
category: project
status: building
audience: internal
last_updated: 2026-11-27
---

# PRD: SleepCraft

## 0. One Paragraph

SleepCraft is a pure-Rust, local-first offline sleep-cycle conductor and hypnogram workstation for sovereign multi-agent fleets. Grounded in biological NREM/REM sleep architecture, Complementary Learning Systems (CLS), Sleep-Time Compute (Letta/Berkeley), SLEEP (Google Research), and SCM (Sleep-Consolidated Memory with Algorithmic Forgetting), it orchestrates structured 02:00 AM offline consolidation passes (`N1Triage -> N2Spindles -> N3SlowWaveNrem -> RemDreaming -> AwakeningGate`) across agent memory stores, quarantines tainted external inputs before REM dreaming, tracks memory entropy reduction, and produces a human-reviewed **Morning Dream Digest**.

## 1. Problem and Users

- **Operator problem today:** Long-running agent workflows accumulate conversational debris, contradictory facts (proactive interference), and unexamined cross-repo failure patterns. Running cleanup during live interactive sessions burns test-time latency and interrupts work; letting an unguarded autonomous script mutate memory overnight risks corrupting durable knowledge or promoting poisoned external text.
- **Agent users:** `SpringboardCraft` (waking SleepCraft on a `0 2 * * *` budget-capped schedule), `SanctuaryCraft` (supplying episodic memories and executing approved redactions), `AuditCraft` (supplying loop/trace histories and auditing every sleep stage), and local agents querying `sleep_list_cycles`, `sleep_get_hypnogram`, and `sleep_get_digest` over MCP `2026-07-28`.
- **Human users:** Primary operator Sandra Schipal reviewing nightly hypnograms, entropy deltas, and Morning Dream Digest proposals in the native `egui 0.37` workstation (`sleepcraft`).

## 2. Premise Check & Clean Fleet Boundary

- **Zero overlap with `SanctuaryCraft` or `SpringboardCraft`:** `SanctuaryCraft` owns the tiered vault and low-level atomic hygiene (`expire_ttls`, `redact`); `SpringboardCraft` owns scheduling, budgets, and the global master kill switch. `SleepCraft` owns the multi-stage biological consolidation state machine, REM taint firewall, hypnogram metrics, and Morning Dream Digest inbox.

## 3. Goals (Testable)

1. **Zero-panic, zero-unsafe core:** `#![forbid(unsafe_code)]`, `clippy -D warnings`, `deny(unwrap_used, expect_used, panic, todo, unimplemented)`.
2. **Deterministic 5-stage sleep state machine:** `N1Triage -> N2Spindles -> N3SlowWaveNrem -> RemDreaming -> AwakeningGate`, persisted to SQLite `WAL` with per-stage durations and entropy deltas.
3. **REM Taint Firewall:** `untrusted_external` and `remote_peer` episodes are quarantined in `N1Triage` and structurally prevented from entering `RemDreaming`.
4. **Human-only Morning Dream Digest approval:** `sleep_decide_proposal` requires `is_human = true` (CLI/GUI) and is explicitly blocked over MCP.
5. **Atomic WAL Backup & Bundled Skills:** Built-in `VACUUM INTO` `backup_snapshot` (LifeboatCraft) + bundled `skills/sleepcraft-workflow/SKILL.md` served via MCP resources and `sleep_skill_read`.
6. **Full Craft Workstation UI:** 9 trade-dress skins, Bookend menu + 10-item Help, hideable left/right sidebars, local-first AI Chat (`Ctrl+J`), visual Hypnogram panel, `--smoke`, >= 20 workspace tests.

## 4. Non-Goals

- Duplicating `SanctuaryCraft`'s tiered vault or `SpringboardCraft`'s cron scheduler.
- Autonomous overnight weight fine-tuning without human approval (`RSICraft` owns evolutionary/LoRA benches).
- Live multi-process RPC adapters to external stores in v0.1 (deferred to v0.2 after the core state machine and digest are proven).
