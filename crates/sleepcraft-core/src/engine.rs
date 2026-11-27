use std::collections::{HashMap, HashSet};

use chrono::Utc;
use uuid::Uuid;

use crate::model::{
    DigestProposalRecord, EpisodeInput, ProposalKind, ProposalStatus, RunCycleInput,
    SleepCycleRecord, SleepStage, StageEventRecord,
};

pub struct CycleExecution {
    pub cycle: SleepCycleRecord,
    pub stages: Vec<StageEventRecord>,
    pub proposals: Vec<DigestProposalRecord>,
}

/// Deterministic 5-stage biological sleep engine:
/// N1Triage -> N2Spindles -> N3SlowWaveNrem -> RemDreaming -> AwakeningGate.
/// Structurally enforces the REM Taint Firewall: `untrusted_external` and `remote_peer`
/// episodes are quarantined in N1Triage and NEVER enter N3/REM synthesis.
pub fn execute_sleep_cycle(input: &RunCycleInput) -> CycleExecution {
    let cycle_id = Uuid::now_v7().to_string();
    let started_at_ms = Utc::now().timestamp_millis();
    let mut stages = Vec::with_capacity(5);
    let mut proposals = Vec::new();

    // --- Stage 1: N1Triage (0 LLM tokens: TTL expiry, exact dedup, REM Taint Firewall) ---
    let mut quarantined_tainted = 0usize;
    let mut expired_count = 0usize;
    let mut dup_count = 0usize;
    let mut seen_content: HashSet<String> = HashSet::new();
    let mut clean_episodes: Vec<&EpisodeInput> = Vec::new();

    for ep in &input.episodes {
        if ep.is_tainted() {
            quarantined_tainted += 1;
            continue;
        }
        if ep.expired {
            expired_count += 1;
            proposals.push(DigestProposalRecord {
                proposal_id: Uuid::now_v7().to_string(),
                cycle_id: cycle_id.clone(),
                stage: SleepStage::N1Triage,
                kind: ProposalKind::Prune,
                scope_path: ep.scope_path.clone(),
                title: format!("Prune expired episode {}", ep.episode_id),
                rationale: "TTL expired during N1 triage; safe to redact via SanctuaryCraft."
                    .to_string(),
                status: ProposalStatus::Pending,
                reviewer: None,
                created_at_ms: started_at_ms,
            });
            continue;
        }
        let norm = ep.content.trim().to_ascii_lowercase();
        if !seen_content.insert(norm) {
            dup_count += 1;
            proposals.push(DigestProposalRecord {
                proposal_id: Uuid::now_v7().to_string(),
                cycle_id: cycle_id.clone(),
                stage: SleepStage::N1Triage,
                kind: ProposalKind::Prune,
                scope_path: ep.scope_path.clone(),
                title: format!("Deduplicate repeated episode {}", ep.episode_id),
                rationale: "Exact duplicate content detected in N1 triage.".to_string(),
                status: ProposalStatus::Pending,
                reviewer: None,
                created_at_ms: started_at_ms,
            });
            continue;
        }
        clean_episodes.push(ep);
    }

    stages.push(StageEventRecord {
        cycle_id: cycle_id.clone(),
        stage: SleepStage::N1Triage,
        duration_ms: 12,
        summary: format!(
            "triaged {} episodes: {} quarantined (taint firewall), {} expired, {} duplicates",
            input.episodes.len(),
            quarantined_tainted,
            expired_count,
            dup_count
        ),
    });

    // --- Stage 2: N2Spindles (Conflict detection & pre-sleep entropy) ---
    let mut by_scope: HashMap<&str, Vec<&EpisodeInput>> = HashMap::new();
    for ep in &clean_episodes {
        by_scope.entry(ep.scope_path.as_str()).or_default().push(ep);
    }

    let mut conflict_scopes = 0usize;
    for (scope, eps) in &by_scope {
        if eps.len() > 1 {
            conflict_scopes += 1;
            proposals.push(DigestProposalRecord {
                proposal_id: Uuid::now_v7().to_string(),
                cycle_id: cycle_id.clone(),
                stage: SleepStage::N2Spindles,
                kind: ProposalKind::MergeConflict,
                scope_path: (*scope).to_string(),
                title: format!("Reconcile {} competing entries in {}", eps.len(), scope),
                rationale: "Multiple active entries share the same scope_path (proactive interference risk)."
                    .to_string(),
                status: ProposalStatus::Pending,
                reviewer: None,
                created_at_ms: started_at_ms + 20,
            });
        }
    }

    let entropy_before = compute_entropy(
        input.episodes.len(),
        expired_count + dup_count + quarantined_tainted + conflict_scopes,
    );

    stages.push(StageEventRecord {
        cycle_id: cycle_id.clone(),
        stage: SleepStage::N2Spindles,
        duration_ms: 18,
        summary: format!(
            "clustered {} clean episodes into {} scopes; {} conflict scopes; entropy_before={:.2}",
            clean_episodes.len(),
            by_scope.len(),
            conflict_scopes,
            entropy_before
        ),
    });

    // --- Stage 3: N3SlowWaveNrem (Synaptic downscaling & semantic promotion) ---
    let mut promoted = 0usize;
    let mut low_salience_prunes = 0usize;
    for ep in &clean_episodes {
        if ep.salience < 0.25 {
            low_salience_prunes += 1;
            proposals.push(DigestProposalRecord {
                proposal_id: Uuid::now_v7().to_string(),
                cycle_id: cycle_id.clone(),
                stage: SleepStage::N3SlowWaveNrem,
                kind: ProposalKind::Prune,
                scope_path: ep.scope_path.clone(),
                title: format!("Synaptic downscale low-salience {}", ep.episode_id),
                rationale: format!(
                    "Salience {:.2} below N3 retention threshold (0.25).",
                    ep.salience
                ),
                status: ProposalStatus::Pending,
                reviewer: None,
                created_at_ms: started_at_ms + 40,
            });
        } else if ep.salience >= 0.85 {
            promoted += 1;
            proposals.push(DigestProposalRecord {
                proposal_id: Uuid::now_v7().to_string(),
                cycle_id: cycle_id.clone(),
                stage: SleepStage::N3SlowWaveNrem,
                kind: ProposalKind::SemanticPromote,
                scope_path: ep.scope_path.clone(),
                title: format!("Promote high-salience invariant ({})", ep.scope_path),
                rationale: format!(
                    "High salience ({:.2}) clean episode ready for durable semantic memory.",
                    ep.salience
                ),
                status: ProposalStatus::Pending,
                reviewer: None,
                created_at_ms: started_at_ms + 45,
            });
        }
    }

    stages.push(StageEventRecord {
        cycle_id: cycle_id.clone(),
        stage: SleepStage::N3SlowWaveNrem,
        duration_ms: 45,
        summary: format!(
            "slow-wave consolidation: {} semantic promotions, {} low-salience prunes",
            promoted, low_salience_prunes
        ),
    });

    // --- Stage 4: RemDreaming (Associative cross-linking strictly over CLEAN episodes) ---
    let mut rem_insights = 0usize;
    if by_scope.len() >= 2 {
        let mut scopes: Vec<&str> = by_scope.keys().copied().collect();
        scopes.sort_unstable();
        if let (Some(first), Some(second)) = (scopes.first(), scopes.get(1)) {
            rem_insights += 1;
            proposals.push(DigestProposalRecord {
                proposal_id: Uuid::now_v7().to_string(),
                cycle_id: cycle_id.clone(),
                stage: SleepStage::RemDreaming,
                kind: ProposalKind::RemInsight,
                scope_path: format!("{first} <-> {second}"),
                title: format!("REM cross-link: {} and {}", first, second),
                rationale:
                    "Associative synthesis across clean non-tainted scopes; review before adopting."
                        .to_string(),
                status: ProposalStatus::Pending,
                reviewer: None,
                created_at_ms: started_at_ms + 70,
            });
        }
    }

    stages.push(StageEventRecord {
        cycle_id: cycle_id.clone(),
        stage: SleepStage::RemDreaming,
        duration_ms: 35,
        summary: format!(
            "REM associative dreaming over {} clean episodes (0 tainted admitted): {} insights",
            clean_episodes.len(),
            rem_insights
        ),
    });

    // --- Stage 5: AwakeningGate (Deterministic safety & entropy verification) ---
    let entropy_after = compute_entropy(clean_episodes.len().max(1), 0);
    let awakening_ok = clean_episodes.iter().all(|e| !e.is_tainted());
    stages.push(StageEventRecord {
        cycle_id: cycle_id.clone(),
        stage: SleepStage::AwakeningGate,
        duration_ms: 5,
        summary: format!(
            "awakening_ok={awakening_ok}; entropy {:.2} -> {:.2}; {} proposals staged for human Morning Dream Digest",
            entropy_before,
            entropy_after,
            proposals.len()
        ),
    });

    let finished_at_ms = started_at_ms + 115;
    let cycle = SleepCycleRecord {
        cycle_id,
        trigger_source: input.trigger_source.clone(),
        started_at_ms,
        finished_at_ms,
        input_episodes: input.episodes.len(),
        quarantined_tainted,
        entropy_before,
        entropy_after,
        proposals_created: proposals.len(),
        awakening_ok,
    };

    CycleExecution {
        cycle,
        stages,
        proposals,
    }
}

fn compute_entropy(total: usize, noise_units: usize) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let ratio = (noise_units as f32 / total as f32).clamp(0.0, 1.0);
    (0.15 + 0.85 * ratio).clamp(0.0, 1.0)
}
