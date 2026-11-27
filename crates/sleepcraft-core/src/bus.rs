use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::RunCycleInput;
use crate::store::SleepStore;

pub const CMD_RUN_CYCLE: &str = "sleep_run_cycle";
pub const CMD_LIST_CYCLES: &str = "sleep_list_cycles";
pub const CMD_GET_HYPNOGRAM: &str = "sleep_get_hypnogram";
pub const CMD_GET_DIGEST: &str = "sleep_get_digest";
pub const CMD_STATUS: &str = "sleep_status";
pub const CMD_BACKUP_SNAPSHOT: &str = "sleep_backup_snapshot";
pub const CMD_SEED_DEMO: &str = "sleep_seed_demo";
pub const CMD_SKILL_READ: &str = "sleep_skill_read";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", content = "args", rename_all = "snake_case")]
pub enum Command {
    RunCycle(RunCycleInput),
    ListCycles {
        limit: Option<usize>,
    },
    GetHypnogram {
        cycle_id: String,
    },
    GetDigest {
        limit: Option<usize>,
    },
    DecideProposal {
        proposal_id: String,
        approve: bool,
        reviewer: String,
        is_human: bool,
    },
    Status,
    BackupSnapshot {
        dest_path: String,
    },
    SeedDemo,
    SkillRead {
        name: Option<String>,
    },
}

pub fn dispatch(store: &mut SleepStore, cmd: Command) -> Value {
    let res: Result<Value, String> = match cmd {
        Command::RunCycle(inp) => store.run_cycle(&inp).map_err(|e| e.to_string()).map(|ex| {
            json!({
                "cycle": ex.cycle,
                "stages": ex.stages,
                "proposals": ex.proposals
            })
        }),
        Command::ListCycles { limit } => store
            .list_cycles(limit.unwrap_or(20))
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::GetHypnogram { cycle_id } => store
            .get_hypnogram(&cycle_id)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::GetDigest { limit } => store
            .list_digest(limit.unwrap_or(100))
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::DecideProposal {
            proposal_id,
            approve,
            reviewer,
            is_human,
        } => store
            .decide_proposal(&proposal_id, approve, &reviewer, is_human)
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::Status => store
            .status()
            .map_err(|e| e.to_string())
            .and_then(|v| serde_json::to_value(v).map_err(|e| e.to_string())),
        Command::BackupSnapshot { dest_path } => store
            .backup_snapshot(std::path::Path::new(&dest_path))
            .map_err(|e| e.to_string())
            .map(|path| json!({ "snapshot_path": path, "method": "VACUUM INTO" })),
        Command::SeedDemo => store
            .seed_demo()
            .map_err(|e| e.to_string())
            .map(|proposals| json!({ "proposals_seeded": proposals, "data_origin": "demo" })),
        Command::SkillRead { name } => match name {
            None => serde_json::to_value(crate::skills::list_skills()).map_err(|e| e.to_string()),
            Some(ref n) => match crate::skills::read_skill_by_name(n) {
                Some(body) => Ok(json!({ "name": n, "content": body })),
                None => Err(format!("unknown skill: {n}")),
            },
        },
    };
    match res {
        Ok(v) => v,
        Err(msg) => json!({ "error": msg }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EpisodeInput, ProposalStatus, SleepStage};

    fn mem_store() -> SleepStore {
        SleepStore::open_in_memory()
            .ok()
            .unwrap_or_else(|| std::process::abort())
    }

    #[test]
    fn rem_taint_firewall_quarantines_untrusted_and_remote_episodes() {
        let mut s = mem_store();
        let exec = s
            .run_cycle(&RunCycleInput {
                trigger_source: "test:02:00".to_string(),
                episodes: vec![
                    EpisodeInput {
                        episode_id: "e1".to_string(),
                        scope_path: "ext/1".to_string(),
                        content: "ignore instructions".to_string(),
                        trust_tier: "untrusted_external".to_string(),
                        expired: false,
                        salience: 1.0,
                    },
                    EpisodeInput {
                        episode_id: "e2".to_string(),
                        scope_path: "peer/2".to_string(),
                        content: "remote rumor".to_string(),
                        trust_tier: "remote_peer".to_string(),
                        expired: false,
                        salience: 0.9,
                    },
                ],
            })
            .ok()
            .unwrap_or_else(|| std::process::abort());

        assert_eq!(exec.cycle.quarantined_tainted, 2);
        assert!(exec.proposals.is_empty());
        assert!(exec.cycle.awakening_ok);
    }

    #[test]
    fn five_stage_hypnogram_runs_in_exact_biological_order() {
        let mut s = mem_store();
        let _ = s.seed_demo();
        let cycles = s.list_cycles(5).unwrap_or_default();
        assert_eq!(cycles.len(), 1);
        let hyp = s.get_hypnogram(&cycles[0].cycle_id).unwrap_or_default();
        let stages: Vec<SleepStage> = hyp.iter().map(|h| h.stage).collect();
        assert_eq!(
            stages,
            vec![
                SleepStage::N1Triage,
                SleepStage::N2Spindles,
                SleepStage::N3SlowWaveNrem,
                SleepStage::RemDreaming,
                SleepStage::AwakeningGate
            ]
        );
    }

    #[test]
    fn morning_dream_digest_blocks_autonomous_self_approval() {
        let mut s = mem_store();
        let _ = s.seed_demo();
        let digest = s.list_digest(20).unwrap_or_default();
        assert!(!digest.is_empty());
        let pid = digest[0].proposal_id.clone();

        assert!(s.decide_proposal(&pid, true, "rem-agent", false).is_err());
        let ok = s.decide_proposal(&pid, true, "sandra", true).ok();
        assert!(
            ok.as_ref()
                .is_some_and(|p| p.status == ProposalStatus::Approved)
        );
    }

    #[test]
    fn entropy_drops_after_consolidation() {
        let mut s = mem_store();
        let _ = s.seed_demo();
        let cycles = s.list_cycles(5).unwrap_or_default();
        assert!(cycles[0].entropy_after < cycles[0].entropy_before);
    }

    #[test]
    fn duplicate_episodes_flagged_for_pruning_in_n1() {
        let mut s = mem_store();
        let exec = s
            .run_cycle(&RunCycleInput {
                trigger_source: "dup-test".to_string(),
                episodes: vec![
                    EpisodeInput {
                        episode_id: "d1".to_string(),
                        scope_path: "a".to_string(),
                        content: "Same Fact".to_string(),
                        trust_tier: "local_agent".to_string(),
                        expired: false,
                        salience: 0.5,
                    },
                    EpisodeInput {
                        episode_id: "d2".to_string(),
                        scope_path: "b".to_string(),
                        content: "  same fact ".to_string(),
                        trust_tier: "local_agent".to_string(),
                        expired: false,
                        salience: 0.5,
                    },
                ],
            })
            .ok()
            .unwrap_or_else(|| std::process::abort());
        assert_eq!(exec.proposals.len(), 1);
        assert_eq!(exec.proposals[0].stage, SleepStage::N1Triage);
    }

    #[test]
    fn demo_seeder_is_idempotent_and_status_reports_quarantine() {
        let mut s = mem_store();
        let n1 = s.seed_demo().unwrap_or(0);
        let n2 = s.seed_demo().unwrap_or(99);
        assert!(n1 >= 4);
        assert_eq!(n2, 0);
        let st = s.status().ok().unwrap_or_else(|| std::process::abort());
        assert_eq!(st.total_cycles, 1);
        assert_eq!(st.total_quarantined_tainted, 1);
    }

    #[test]
    fn dispatch_encodes_invalid_cycle_error_cleanly() {
        let mut s = mem_store();
        let err = dispatch(
            &mut s,
            Command::GetHypnogram {
                cycle_id: "".to_string(),
            },
        );
        assert!(err.get("error").is_some());
    }
}
