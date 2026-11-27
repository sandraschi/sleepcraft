use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::{MAX_IDENT_LEN, SleepError, SleepResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SleepStage {
    Wake,
    N1Triage,
    N2Spindles,
    N3SlowWaveNrem,
    RemDreaming,
    AwakeningGate,
}

impl SleepStage {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Wake => "wake",
            Self::N1Triage => "n1_triage",
            Self::N2Spindles => "n2_spindles",
            Self::N3SlowWaveNrem => "n3_slow_wave_nrem",
            Self::RemDreaming => "rem_dreaming",
            Self::AwakeningGate => "awakening_gate",
        }
    }

    /// Relative depth for visual hypnogram rendering (0 = Wake, 3 = Deep N3, 2 = REM).
    pub fn hypnogram_depth(&self) -> u8 {
        match self {
            Self::Wake | Self::AwakeningGate => 0,
            Self::N1Triage => 1,
            Self::N2Spindles | Self::RemDreaming => 2,
            Self::N3SlowWaveNrem => 3,
        }
    }
}

impl FromStr for SleepStage {
    type Err = SleepError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "wake" => Ok(Self::Wake),
            "n1_triage" | "n1" => Ok(Self::N1Triage),
            "n2_spindles" | "n2" => Ok(Self::N2Spindles),
            "n3_slow_wave_nrem" | "n3" => Ok(Self::N3SlowWaveNrem),
            "rem_dreaming" | "rem" => Ok(Self::RemDreaming),
            "awakening_gate" | "awakening" => Ok(Self::AwakeningGate),
            other => Err(SleepError::InvalidInput(format!(
                "unknown sleep stage '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Prune,
    MergeConflict,
    SemanticPromote,
    RemInsight,
    RsiCandidate,
}

impl ProposalKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Prune => "prune",
            Self::MergeConflict => "merge_conflict",
            Self::SemanticPromote => "semantic_promote",
            Self::RemInsight => "rem_insight",
            Self::RsiCandidate => "rsi_candidate",
        }
    }
}

impl FromStr for ProposalKind {
    type Err = SleepError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "prune" => Ok(Self::Prune),
            "merge_conflict" => Ok(Self::MergeConflict),
            "semantic_promote" => Ok(Self::SemanticPromote),
            "rem_insight" => Ok(Self::RemInsight),
            "rsi_candidate" => Ok(Self::RsiCandidate),
            other => Err(SleepError::InvalidInput(format!(
                "unknown proposal kind '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    Pending,
    Approved,
    Rejected,
}

impl ProposalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}

impl FromStr for ProposalStatus {
    type Err = SleepError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "rejected" => Ok(Self::Rejected),
            other => Err(SleepError::InvalidInput(format!(
                "unknown proposal status '{other}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpisodeInput {
    pub episode_id: String,
    pub scope_path: String,
    pub content: String,
    /// Trust tier (`human_verified`, `local_agent`, `remote_peer`, `untrusted_external`).
    pub trust_tier: String,
    #[serde(default)]
    pub expired: bool,
    #[serde(default = "default_salience")]
    pub salience: f32,
}

fn default_salience() -> f32 {
    0.5
}

impl EpisodeInput {
    pub fn is_tainted(&self) -> bool {
        matches!(
            self.trust_tier.trim().to_ascii_lowercase().as_str(),
            "untrusted_external" | "remote_peer" | "untrusted" | "remote"
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunCycleInput {
    #[serde(default = "default_trigger")]
    pub trigger_source: String,
    pub episodes: Vec<EpisodeInput>,
}

fn default_trigger() -> String {
    "springboardcraft:02:00".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SleepCycleRecord {
    pub cycle_id: String,
    pub trigger_source: String,
    pub started_at_ms: i64,
    pub finished_at_ms: i64,
    pub input_episodes: usize,
    pub quarantined_tainted: usize,
    pub entropy_before: f32,
    pub entropy_after: f32,
    pub proposals_created: usize,
    pub awakening_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageEventRecord {
    pub cycle_id: String,
    pub stage: SleepStage,
    pub duration_ms: u64,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DigestProposalRecord {
    pub proposal_id: String,
    pub cycle_id: String,
    pub stage: SleepStage,
    pub kind: ProposalKind,
    pub scope_path: String,
    pub title: String,
    pub rationale: String,
    pub status: ProposalStatus,
    pub reviewer: Option<String>,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SleepStatus {
    pub total_cycles: usize,
    pub pending_proposals: usize,
    pub approved_proposals: usize,
    pub total_quarantined_tainted: usize,
}

pub fn validate_ident(field: &str, val: &str) -> SleepResult<()> {
    let t = val.trim();
    if t.is_empty() {
        return Err(SleepError::InvalidInput(format!("{field} cannot be empty")));
    }
    if t.len() > MAX_IDENT_LEN {
        return Err(SleepError::InvalidInput(format!(
            "{field} exceeds max length ({MAX_IDENT_LEN} bytes)"
        )));
    }
    Ok(())
}
