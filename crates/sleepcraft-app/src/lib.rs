#![forbid(unsafe_code)]

pub mod help;
pub mod llm;
pub mod skins;

use std::path::PathBuf;

use chrono::Utc;
use egui::{RichText, ScrollArea, Ui};

use sleepcraft_core::bus::{Command, dispatch};
use sleepcraft_core::model::{
    DigestProposalRecord, ProposalStatus, SleepCycleRecord, SleepStage, SleepStatus,
    StageEventRecord,
};
use sleepcraft_core::skills;
use sleepcraft_core::store::SleepStore;

use crate::llm::{ChatPersonality, ChatSession, LlmProvider, default_models_for_provider};
use crate::skins::{BackdropStyle, Palette, SkinId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Hypnogram,
    Digest,
    LlmSettings,
}

impl ActiveTab {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Hypnogram, "Hypnogram & Cycles"),
        (Self::Digest, "Morning Dream Digest"),
        (Self::LlmSettings, "LLM & Settings"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightPaneTab {
    AiChat,
    Metadata,
}

/// Embeddable Hypnogram & Morning Dream Digest widget.
pub struct SleepCraftView {
    store: SleepStore,
    pub db_label: String,
    pub active_tab: ActiveTab,
    pub right_tab: RightPaneTab,
    pub skin: SkinId,
    pub backdrop: BackdropStyle,
    pub last_dark_skin: SkinId,
    pub show_left_sidebar: bool,
    pub show_right_sidebar: bool,
    pub show_tab_bar: bool,
    pub zoom: f32,
    pub status: SleepStatus,
    pub selected_cycle: Option<String>,
    pub selected_proposal: Option<DigestProposalRecord>,
    pub cycles: Vec<SleepCycleRecord>,
    pub hypnogram: Vec<StageEventRecord>,
    pub digest: Vec<DigestProposalRecord>,
    pub chat: ChatSession,
    pub status_line: String,
}

impl SleepCraftView {
    pub fn from_db_path(path: PathBuf) -> Result<Self, String> {
        let label = path.display().to_string();
        let store = SleepStore::open(&path).map_err(|e| format!("open db: {e}"))?;
        let mut view = Self::new_with_store(store, label);
        view.refresh();
        Ok(view)
    }

    pub fn new_in_memory() -> Result<Self, String> {
        let store = SleepStore::open_in_memory().map_err(|e| format!("mem db: {e}"))?;
        let mut view = Self::new_with_store(store, ":memory:".to_string());
        view.refresh();
        Ok(view)
    }

    fn new_with_store(store: SleepStore, db_label: String) -> Self {
        Self {
            store,
            db_label,
            active_tab: ActiveTab::Hypnogram,
            right_tab: RightPaneTab::AiChat,
            skin: SkinId::BattleConsole,
            backdrop: SkinId::BattleConsole.recommended_backdrop(),
            last_dark_skin: SkinId::BattleConsole,
            show_left_sidebar: true,
            show_right_sidebar: true,
            show_tab_bar: true,
            zoom: 1.0,
            status: SleepStatus {
                total_cycles: 0,
                pending_proposals: 0,
                approved_proposals: 0,
                total_quarantined_tainted: 0,
            },
            selected_cycle: None,
            selected_proposal: None,
            cycles: Vec::new(),
            hypnogram: Vec::new(),
            digest: Vec::new(),
            chat: ChatSession::new("SleepCraft"),
            status_line: "Ready (Awake)".to_string(),
        }
    }

    pub fn toggle_light_dark(&mut self) {
        if self.skin.is_light() {
            self.skin = self.last_dark_skin;
        } else {
            self.last_dark_skin = self.skin;
            self.skin = SkinId::DaylightStudio;
        }
    }

    pub fn cycle_skin(&mut self) {
        self.skin = self.skin.next();
        if !self.skin.is_light() {
            self.last_dark_skin = self.skin;
        }
    }

    pub fn seed_demo(&mut self) {
        let val = dispatch(&mut self.store, Command::SeedDemo);
        let n = val
            .get("proposals_seeded")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        self.status_line = format!("Simulated 02:00 AM sleep cycle ({n} digest proposals)");
        self.refresh();
    }

    pub fn export_atomic_snapshot(&mut self) {
        let ts = Utc::now().format("%Y%m%d_%H%M%S");
        let dest = std::env::temp_dir().join(format!("sleepcraft-snapshot-{ts}.db"));
        match self.store.backup_snapshot(&dest) {
            Ok(p) => self.status_line = format!("Atomic WAL snapshot written: {p}"),
            Err(e) => self.status_line = format!("Snapshot failed: {e}"),
        }
    }

    pub fn decide_proposal_human(&mut self, proposal_id: &str, approve: bool) {
        match self
            .store
            .decide_proposal(proposal_id, approve, "sandra", true)
        {
            Ok(p) => {
                self.status_line = format!("Proposal {} -> {}", p.proposal_id, p.status.as_str());
                self.refresh();
            }
            Err(e) => self.status_line = format!("Decision failed: {e}"),
        }
    }

    pub fn refresh(&mut self) {
        self.status = self.store.status().unwrap_or(SleepStatus {
            total_cycles: 0,
            pending_proposals: 0,
            approved_proposals: 0,
            total_quarantined_tainted: 0,
        });
        self.cycles = self.store.list_cycles(50).unwrap_or_default();
        if self.selected_cycle.is_none()
            && let Some(first) = self.cycles.first()
        {
            self.selected_cycle = Some(first.cycle_id.clone());
        }
        if let Some(ref cid) = self.selected_cycle {
            self.hypnogram = self.store.get_hypnogram(cid).unwrap_or_default();
        } else {
            self.hypnogram.clear();
        }
        self.digest = self.store.list_digest(200).unwrap_or_default();
    }

    fn current_preprompt(&self) -> String {
        let live = serde_json::to_string(&self.status).unwrap_or_else(|_| "{}".to_string());
        let sel = self
            .selected_proposal
            .as_ref()
            .and_then(|p| serde_json::to_string_pretty(p).ok())
            .unwrap_or_default();
        self.chat
            .build_preprompt("SleepCraft", &skills::combined_skills_prompt(), &live, &sel)
    }

    pub fn show_left_sidebar(&mut self, ui: &mut Ui) {
        let pal = Palette::for_skin(self.skin);
        ui.heading(RichText::new("SleepCraft").color(pal.accent));
        ui.label(RichText::new("NREM/REM Conductor").color(pal.text_muted));
        ui.separator();
        for (tab, label) in ActiveTab::ALL {
            let text = if tab == ActiveTab::Digest && self.status.pending_proposals > 0 {
                format!("{label} ({})", self.status.pending_proposals)
            } else {
                label.to_string()
            };
            ui.selectable_value(&mut self.active_tab, tab, text);
        }
        ui.separator();
        ui.label(
            RichText::new("Quick Actions")
                .strong()
                .color(pal.text_muted),
        );
        if ui.button("Seed 02:00 AM Demo").clicked() {
            self.seed_demo();
        }
        if ui.button("Atomic Snapshot").clicked() {
            self.export_atomic_snapshot();
        }
    }

    pub fn show_right_sidebar(&mut self, ui: &mut Ui) {
        let pal = Palette::for_skin(self.skin);
        self.chat.poll();

        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.right_tab,
                RightPaneTab::AiChat,
                "AI Chat (Ctrl+J)",
            );
            ui.selectable_value(&mut self.right_tab, RightPaneTab::Metadata, "Metadata");
        });
        ui.separator();

        match self.right_tab {
            RightPaneTab::AiChat => {
                if !self
                    .chat
                    .settings
                    .provider
                    .is_local(&self.chat.settings.endpoint)
                {
                    ui.label(
                        RichText::new(format!("Cloud provider: {}", self.chat.settings.endpoint))
                            .strong()
                            .color(pal.warn),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} / {}",
                            self.chat.settings.provider.label(),
                            self.chat.settings.model
                        ))
                        .color(pal.accent),
                    );
                    if ui.small_button("View Prompt").clicked() {
                        self.chat.show_prompt_modal = !self.chat.show_prompt_modal;
                    }
                    if ui.small_button("Clear").clicked() {
                        self.chat.messages.clear();
                    }
                });
                if self.chat.show_prompt_modal {
                    ui.group(|ui| {
                        ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                            ui.code(self.current_preprompt());
                        });
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("sleep_chat_personality")
                        .selected_text(self.chat.settings.personality.label())
                        .width(148.0)
                        .show_ui(ui, |ui| {
                            for persona in ChatPersonality::ALL {
                                ui.selectable_value(
                                    &mut self.chat.settings.personality,
                                    persona,
                                    persona.label(),
                                );
                            }
                        });
                    if ui.small_button("Export .md").clicked() {
                        match self.chat.export_to_file("SleepCraft", "SleepCraft") {
                            Ok(p) => self.status_line = format!("Exported chat: {}", p.display()),
                            Err(e) => self.status_line = format!("Export failed: {e}"),
                        }
                    }
                    if ui.small_button("Copy MD").clicked() {
                        ui.ctx().copy_text(self.chat.export_markdown("SleepCraft"));
                        self.status_line = "Copied chat Markdown to clipboard".to_string();
                    }
                });
                ui.separator();
                let mut copy_msg: Option<String> = None;
                let scroll_h = (ui.available_height() - 150.0).max(160.0);
                ScrollArea::vertical()
                    .id_salt("sleep_chat_scroll")
                    .max_height(scroll_h)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if self.chat.messages.is_empty() {
                            ui.label(
                                RichText::new("Ask about hypnogram stages, REM taint quarantine, or Morning Dream Digest diffs.")
                                    .color(pal.text_muted),
                            );
                        }
                        for msg in &self.chat.messages {
                            let color = if msg.is_error {
                                pal.danger
                            } else if msg.role == "user" {
                                pal.accent
                            } else {
                                pal.text_primary
                            };
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{}:", msg.role))
                                        .strong()
                                        .color(color),
                                );
                                if msg.role == "assistant"
                                    && !msg.is_error
                                    && ui.small_button("Copy").clicked()
                                {
                                    copy_msg = Some(msg.content.clone());
                                }
                            });
                            ui.label(RichText::new(&msg.content).color(color));
                            ui.add_space(4.0);
                        }
                        if self.chat.busy {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new("Querying LLM...").color(pal.warn));
                            });
                        }
                    });
                if let Some(txt) = copy_msg {
                    ui.ctx().copy_text(txt);
                }
                ui.separator();
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut self.chat.draft)
                        .desired_rows(3)
                        .hint_text("Ask SleepCraft (Ctrl+Enter to send)..."),
                );
                let ctrl_enter = resp.has_focus()
                    && ui
                        .ctx()
                        .input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    let can_send = !self.chat.busy && !self.chat.draft.trim().is_empty();
                    if ui
                        .add_enabled(can_send, egui::Button::new("Send"))
                        .clicked()
                        || (ctrl_enter && can_send)
                    {
                        let pre = self.current_preprompt();
                        self.chat.send(pre);
                    }
                    let can_retry =
                        !self.chat.busy && self.chat.messages.iter().any(|m| m.role == "user");
                    if ui
                        .add_enabled(can_retry, egui::Button::new("Retry"))
                        .clicked()
                    {
                        let pre = self.current_preprompt();
                        self.chat.retry_last(pre);
                    }
                    if ui.button("LLM Settings").clicked() {
                        self.active_tab = ActiveTab::LlmSettings;
                    }
                });
            }
            RightPaneTab::Metadata => {
                if let Some(ref p) = self.selected_proposal {
                    ui.label(
                        RichText::new("Proposal Metadata")
                            .strong()
                            .color(pal.accent),
                    );
                    ui.label(format!("ID: {}", p.proposal_id));
                    ui.label(format!("Stage: {}", p.stage.as_str()));
                    ui.label(format!("Kind: {}", p.kind.as_str()));
                    ui.label(format!("Scope: {}", p.scope_path));
                    ui.label(format!("Status: {}", p.status.as_str()));
                    ui.separator();
                    ui.label(&p.title);
                    ui.code(&p.rationale);
                } else {
                    ui.label(
                        RichText::new("Select a Morning Dream Digest proposal to inspect details.")
                            .color(pal.text_muted),
                    );
                }
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let pal = Palette::for_skin(self.skin);

        if self.show_tab_bar {
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in ActiveTab::ALL {
                    ui.selectable_value(&mut self.active_tab, tab, label);
                }
                ui.separator();
                if ui.button(format!("Skin: {}", self.skin.label())).clicked() {
                    self.cycle_skin();
                }
                let mode_btn = if self.skin.is_light() {
                    "Dark"
                } else {
                    "Light"
                };
                if ui.button(mode_btn).clicked() {
                    self.toggle_light_dark();
                }
                if ui.button("Refresh").clicked() {
                    self.refresh();
                }
            });
            ui.separator();
        }

        // KPI strip
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Cycles: {}", self.status.total_cycles))
                    .strong()
                    .color(pal.text_primary),
            );
            ui.separator();
            ui.label(
                RichText::new(format!("Pending Digest: {}", self.status.pending_proposals))
                    .strong()
                    .color(pal.warn),
            );
            ui.separator();
            ui.label(
                RichText::new(format!("Approved: {}", self.status.approved_proposals))
                    .color(pal.ok),
            );
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "Tainted Quarantined: {}",
                    self.status.total_quarantined_tainted
                ))
                .strong()
                .color(pal.danger),
            );
        });
        ui.separator();

        match self.active_tab {
            ActiveTab::Hypnogram => self.show_hypnogram(ui, pal),
            ActiveTab::Digest => self.show_digest(ui, pal),
            ActiveTab::LlmSettings => self.show_llm_settings(ui, pal),
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new(&self.status_line).color(pal.text_muted));
            ui.separator();
            ui.label(RichText::new(format!("DB: {}", self.db_label)).color(pal.text_muted));
            ui.separator();
            ui.label(
                RichText::new(format!("Zoom: {}%", (self.zoom * 100.0).round() as i32))
                    .color(pal.text_muted),
            );
        });
    }

    fn show_hypnogram(&mut self, ui: &mut Ui, pal: Palette) {
        ui.columns(2, |cols| {
            cols[0].heading("Sleep Cycles");
            ScrollArea::vertical()
                .id_salt("sleep_cycles")
                .max_height(380.0)
                .show(&mut cols[0], |ui| {
                    if self.cycles.is_empty() {
                        ui.label(
                            RichText::new("No sleep cycles yet. Click 'Seed 02:00 AM Demo'.")
                                .color(pal.text_muted),
                        );
                    }
                    let list = self.cycles.clone();
                    for c in list {
                        let sel = self.selected_cycle.as_deref() == Some(c.cycle_id.as_str());
                        let lbl = format!(
                            "{} | ep:{} | taint:{} | entropy {:.2}->{:.2}",
                            c.trigger_source,
                            c.input_episodes,
                            c.quarantined_tainted,
                            c.entropy_before,
                            c.entropy_after
                        );
                        if ui.selectable_label(sel, lbl).clicked() {
                            self.selected_cycle = Some(c.cycle_id.clone());
                            self.hypnogram =
                                self.store.get_hypnogram(&c.cycle_id).unwrap_or_default();
                        }
                    }
                });

            cols[1].heading("Hypnogram Timeline (N1 -> N2 -> N3 -> REM -> Awakening)");
            ScrollArea::vertical()
                .id_salt("hypnogram_stages")
                .max_height(380.0)
                .show(&mut cols[1], |ui| {
                    for st in &self.hypnogram {
                        let depth = st.stage.hypnogram_depth();
                        let bar = "#".repeat(usize::from(depth + 1) * 4);
                        let color = match st.stage {
                            SleepStage::RemDreaming => pal.accent,
                            SleepStage::N3SlowWaveNrem => pal.local_badge,
                            SleepStage::AwakeningGate => pal.ok,
                            _ => pal.text_primary,
                        };
                        ui.group(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "[{:<16}] {bar} ({} ms)",
                                    st.stage.as_str(),
                                    st.duration_ms
                                ))
                                .strong()
                                .color(color),
                            );
                            ui.label(RichText::new(&st.summary).color(pal.text_muted));
                        });
                    }
                });
        });
    }

    fn show_digest(&mut self, ui: &mut Ui, pal: Palette) {
        let mut decision: Option<(String, bool)> = None;
        ScrollArea::vertical().show(ui, |ui| {
            if self.digest.is_empty() {
                ui.label(
                    RichText::new("No Morning Dream Digest proposals yet.").color(pal.text_muted),
                );
            }
            let list = self.digest.clone();
            for p in list {
                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        let color = match p.status {
                            ProposalStatus::Pending => pal.warn,
                            ProposalStatus::Approved => pal.ok,
                            ProposalStatus::Rejected => pal.danger,
                        };
                        ui.label(
                            RichText::new(format!("[{}]", p.status.as_str()))
                                .strong()
                                .color(color),
                        );
                        ui.label(
                            RichText::new(format!("[{} / {}]", p.stage.as_str(), p.kind.as_str()))
                                .color(pal.accent),
                        );
                        if ui
                            .selectable_label(
                                self.selected_proposal
                                    .as_ref()
                                    .is_some_and(|s| s.proposal_id == p.proposal_id),
                                RichText::new(&p.title).strong().color(pal.text_primary),
                            )
                            .clicked()
                        {
                            self.selected_proposal = Some(p.clone());
                            self.right_tab = RightPaneTab::Metadata;
                        }
                    });
                    ui.label(RichText::new(&p.rationale).color(pal.text_muted));
                    if p.status == ProposalStatus::Pending {
                        ui.horizontal(|ui| {
                            if ui.button("Approve (Human)").clicked() {
                                decision = Some((p.proposal_id.clone(), true));
                            }
                            if ui.button("Reject").clicked() {
                                decision = Some((p.proposal_id.clone(), false));
                            }
                        });
                    }
                });
            }
        });
        if let Some((pid, approve)) = decision {
            self.decide_proposal_human(&pid, approve);
        }
    }

    fn show_llm_settings(&mut self, ui: &mut Ui, pal: Palette) {
        ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Appearance, Trade Dress & AI Chat Settings");
            ui.separator();
            ui.label(RichText::new("Studio Skin (9 DJCraft Presets)").strong());
            ui.horizontal_wrapped(|ui| {
                for skin in SkinId::ALL {
                    if ui
                        .selectable_label(self.skin == skin, skin.label())
                        .clicked()
                    {
                        self.skin = skin;
                        self.backdrop = skin.recommended_backdrop();
                        if !skin.is_light() {
                            self.last_dark_skin = skin;
                        }
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Backdrop Pattern (7 Procedural Patterns)").strong());
            ui.horizontal_wrapped(|ui| {
                for bg in BackdropStyle::ALL {
                    if ui
                        .selectable_label(self.backdrop == bg, bg.label())
                        .clicked()
                    {
                        self.backdrop = bg;
                    }
                }
            });
            ui.separator();
            ui.label(RichText::new("AI Chat Personality").strong());
            ui.horizontal_wrapped(|ui| {
                for persona in ChatPersonality::ALL {
                    if ui
                        .selectable_label(
                            self.chat.settings.personality == persona,
                            persona.label(),
                        )
                        .clicked()
                    {
                        self.chat.settings.personality = persona;
                    }
                }
            });
            ui.label(
                RichText::new(self.chat.settings.personality.prompt_directive())
                    .color(pal.text_muted),
            );
            ui.separator();
            ui.label(
                RichText::new("Local Ollama is default. API keys stay in environment variables.")
                    .color(pal.text_muted),
            );
            ui.horizontal(|ui| {
                ui.label("Provider:");
                if ui
                    .selectable_value(
                        &mut self.chat.settings.provider,
                        LlmProvider::Ollama,
                        "Ollama (Local)",
                    )
                    .clicked()
                {
                    self.chat.available_models =
                        default_models_for_provider(LlmProvider::Ollama, &self.chat.settings.model);
                }
                if ui
                    .selectable_value(
                        &mut self.chat.settings.provider,
                        LlmProvider::OpenAiCompatible,
                        "OpenAI-Compatible",
                    )
                    .clicked()
                {
                    self.chat.available_models = default_models_for_provider(
                        LlmProvider::OpenAiCompatible,
                        &self.chat.settings.model,
                    );
                }
            });
            ui.horizontal(|ui| {
                ui.label("Endpoint URL:");
                ui.text_edit_singleline(&mut self.chat.settings.endpoint);
            });
            ui.horizontal(|ui| {
                ui.label("Model Selector:");
                egui::ComboBox::from_id_salt("sleep_model_selector")
                    .selected_text(&self.chat.settings.model)
                    .width(240.0)
                    .show_ui(ui, |ui| {
                        for m in &self.chat.available_models {
                            ui.selectable_value(&mut self.chat.settings.model, m.clone(), m);
                        }
                    });
                if ui.button("Refresh Models").clicked() {
                    match self.chat.refresh_models() {
                        Ok(n) => self.status_line = format!("Loaded {n} models"),
                        Err(e) => self.status_line = e,
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Custom Model Override:");
                ui.text_edit_singleline(&mut self.chat.settings.model);
            });
            ui.horizontal(|ui| {
                ui.label("Temperature:");
                ui.add(egui::Slider::new(
                    &mut self.chat.settings.temperature,
                    0.0..=1.5,
                ));
            });
            ui.horizontal(|ui| {
                ui.label("Context (num_ctx):");
                ui.add(egui::DragValue::new(&mut self.chat.settings.num_ctx).range(2048..=131072));
            });
            ui.horizontal(|ui| {
                ui.label("API Key Env Var:");
                ui.text_edit_singleline(&mut self.chat.settings.api_key_env);
            });
            ui.label("Extra User Instructions:");
            ui.text_edit_multiline(&mut self.chat.settings.extra_instructions);
            if ui.button("Save LLM Settings").clicked() {
                match self.chat.settings.save("SleepCraft") {
                    Ok(()) => self.status_line = "Saved LLM settings".to_string(),
                    Err(e) => self.status_line = format!("Save failed: {e}"),
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_view_seed_and_human_digest_approval() {
        let mut view = SleepCraftView::new_in_memory()
            .ok()
            .unwrap_or_else(|| std::process::abort());
        view.seed_demo();
        assert_eq!(view.cycles.len(), 1);
        assert_eq!(view.hypnogram.len(), 5);
        assert!(!view.digest.is_empty());

        let pid = view.digest[0].proposal_id.clone();
        view.decide_proposal_human(&pid, true);
        assert_eq!(view.status.approved_proposals, 1);
    }

    #[test]
    fn all_nine_trade_dress_skins_maintain_high_contrast() {
        let light = Palette::for_skin(SkinId::DaylightStudio);
        let lsum = u16::from(light.text_primary.r())
            + u16::from(light.text_primary.g())
            + u16::from(light.text_primary.b());
        assert!(lsum < 150);
        for skin in SkinId::ALL {
            if !skin.is_light() {
                let p = Palette::for_skin(skin);
                let sum = u16::from(p.text_primary.r())
                    + u16::from(p.text_primary.g())
                    + u16::from(p.text_primary.b());
                assert!(sum > 600);
            }
        }
    }

    #[test]
    fn skin_cycling_and_light_dark_toggle_preserve_last_dark_skin() {
        let mut view = SleepCraftView::new_in_memory()
            .ok()
            .unwrap_or_else(|| std::process::abort());
        view.skin = SkinId::LcarsStarfleet;
        view.toggle_light_dark();
        assert_eq!(view.skin, SkinId::DaylightStudio);
        view.toggle_light_dark();
        assert_eq!(view.skin, SkinId::LcarsStarfleet);
    }

    #[test]
    fn hypnogram_depths_order_deep_n3_deepest() {
        assert_eq!(SleepStage::Wake.hypnogram_depth(), 0);
        assert_eq!(SleepStage::N1Triage.hypnogram_depth(), 1);
        assert_eq!(SleepStage::RemDreaming.hypnogram_depth(), 2);
        assert_eq!(SleepStage::N3SlowWaveNrem.hypnogram_depth(), 3);
    }

    #[test]
    fn default_sidebars_and_tab_bar_visible() {
        let view = SleepCraftView::new_in_memory()
            .ok()
            .unwrap_or_else(|| std::process::abort());
        assert!(view.show_left_sidebar);
        assert!(view.show_right_sidebar);
        assert!(view.show_tab_bar);
    }
}
