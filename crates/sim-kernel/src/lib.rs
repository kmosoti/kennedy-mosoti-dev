#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod rollout;
pub mod specs;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use graph_ir::fnv1a_32;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteView {
    Kennedy,
    Moiric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoiricRepo {
    HexCore,
    Milieu,
    Nomos,
    FabricO11y,
    Realms,
    Hephaestus,
}

impl MoiricRepo {
    pub const ALL: [Self; 6] = [
        Self::HexCore,
        Self::Milieu,
        Self::Nomos,
        Self::FabricO11y,
        Self::Realms,
        Self::Hephaestus,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::HexCore => "hexcore",
            Self::Milieu => "milieu",
            Self::Nomos => "nomos",
            Self::FabricO11y => "fabrico11y",
            Self::Realms => "realms",
            Self::Hephaestus => "hephaestus",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::HexCore => "HexCore",
            Self::Milieu => "Milieu",
            Self::Nomos => "Nomos",
            Self::FabricO11y => "FabricO11y",
            Self::Realms => "Realms",
            Self::Hephaestus => "Hephaestus",
        }
    }

    pub fn layer_label(self) -> &'static str {
        match self {
            Self::HexCore => "AI coding assistants",
            Self::Milieu => "Approving AI actions",
            Self::Nomos => "Server setup",
            Self::FabricO11y => "Server monitoring",
            Self::Realms => "Technical documents",
            Self::Hephaestus => "Version history",
        }
    }

    pub fn repo_url(self) -> &'static str {
        match self {
            Self::HexCore => "https://github.com/MoiricDev/HexCore",
            Self::Milieu => "https://github.com/MoiricDev/Milieu",
            Self::Nomos => "https://github.com/MoiricDev/Nomos",
            Self::FabricO11y => "https://github.com/MoiricDev/FabricO11y",
            Self::Realms => "https://github.com/MoiricDev/Realms",
            Self::Hephaestus => "https://github.com/MoiricDev/Hephaestus",
        }
    }

    pub fn status_label(self) -> &'static str {
        match self {
            Self::Hephaestus => "Early release, v0.1.0-alpha.1",
            _ => "In development",
        }
    }

    pub fn plain_summary(self) -> &'static str {
        match self {
            Self::HexCore => {
                "Makes an AI coding assistant prove its fix works before anyone trusts it."
            }
            Self::Milieu => {
                "A screen where a person reviews and approves what an AI assistant wants to do."
            }
            Self::Nomos => {
                "Keeps Linux servers set up the way you asked, and puts them right when something changes."
            }
            Self::FabricO11y => {
                "Collects activity records from servers without losing any when the network drops."
            }
            Self::Realms => {
                "Publishes technical documents where every claim has to link to its evidence."
            }
            Self::Hephaestus => {
                "Stores the history of a code project, keeps only one copy of repeated data, and records every check."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepoAction {
    HexCoreTurn,
    HexCoreWarrant,
    HexCoreMutateDigest,
    MilieuRequestApproval,
    MilieuApprove,
    MilieuReplayVcr,
    NomosInjectDrift,
    NomosTrace,
    NomosEnforce,
    FabricToggleLink,
    RealmsPublishCited,
    RealmsSubmitUncited,
    RealmsCutEdition,
    HephaestusWriteBundle,
    HephaestusRetryDigest,
    HephaestusAttachVerdict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoreInput {
    SetSite(SiteView),
    SelectRepo(MoiricRepo),
    ToggleDrain,
    Action(RepoAction),
    Tick { dt_ms: u32, now_ms: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub seq: u64,
    pub hash: String,
    pub prev: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectCommand {
    LedgerAppended(LedgerEntry),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimState {
    pub site: SiteView,
    pub repo: MoiricRepo,
    pub drain: bool,
    pub pipe_fill: f32,
    pub hx_turn: u32,
    pub hx_cached_bytes: u32,
    pub hx_digest: String,
    pub hx_facts_valid: bool,
    pub hx_warrant: String,
    pub ml_approval: String,
    pub ml_vcr_playing: bool,
    pub nm_time_ms: u32,
    pub nm_cycle: u32,
    pub nm_drift: Vec<u8>,
    pub nm_trace_only: bool,
    pub fb_link_cut: bool,
    pub fb_queue: f32,
    pub rm_edition_a: u32,
    pub rm_edition_b: u32,
    pub rm_claims_a: u32,
    pub rm_claims_b: u32,
    pub rm_rejected: u32,
    pub hp_commit_hash: String,
    pub hp_bundles: u32,
    pub hp_deduped: u32,
    pub hp_observations: u32,
    pub hp_digest: String,
    pub ledger_seq: u64,
    pub ledger_prev: String,
    pub ledger: Vec<LedgerEntry>,
}

impl Default for SimState {
    fn default() -> Self {
        Self {
            site: SiteView::Kennedy,
            repo: MoiricRepo::HexCore,
            drain: false,
            pipe_fill: 0.28,
            hx_turn: 1,
            hx_cached_bytes: 3183,
            hx_digest: String::from("a4c910"),
            hx_facts_valid: true,
            hx_warrant: String::from("unverified"),
            ml_approval: String::from("idle"),
            ml_vcr_playing: false,
            nm_time_ms: 0,
            nm_cycle: 0,
            nm_drift: Vec::new(),
            nm_trace_only: false,
            fb_link_cut: false,
            fb_queue: 0.0,
            rm_edition_a: 1,
            rm_edition_b: 1,
            rm_claims_a: 3,
            rm_claims_b: 2,
            rm_rejected: 0,
            hp_commit_hash: String::from("c8f10d"),
            hp_bundles: 2,
            hp_deduped: 0,
            hp_observations: 1,
            hp_digest: String::from("b2e441"),
            ledger_seq: 0,
            ledger_prev: String::from("00000000"),
            ledger: Vec::new(),
        }
    }
}

pub fn step(state: &mut SimState, input: CoreInput) -> Vec<EffectCommand> {
    let mut effects = Vec::new();
    match input {
        CoreInput::SetSite(site) => state.site = site,
        CoreInput::SelectRepo(repo) => {
            state.repo = repo;
            push_ledger(state, format!("Opened {}", repo.name()), &mut effects);
        }
        CoreInput::ToggleDrain => {
            state.drain = !state.drain;
            state.pipe_fill = if state.drain { 0.12 } else { 0.25 };
        }
        CoreInput::Action(action) => apply_action(state, action, &mut effects),
        CoreInput::Tick { dt_ms, .. } => {
            let dt = (dt_ms.min(100) as f32) / 1000.0;
            state.pipe_fill = if state.drain {
                0.12
            } else {
                (state.pipe_fill + dt * 0.22).min(1.0)
            };
            if state.fb_link_cut {
                state.fb_queue = (state.fb_queue + dt * 5.0).min(40.0);
            } else {
                state.fb_queue = (state.fb_queue - dt * 14.0).max(0.0);
            }
            if state.repo == MoiricRepo::Nomos {
                let prev = state.nm_time_ms;
                state.nm_time_ms = state.nm_time_ms.saturating_add(dt_ms);
                if state.nm_time_ms >= 8_000 {
                    state.nm_time_ms = 0;
                    state.nm_cycle = state.nm_cycle.wrapping_add(1);
                    state.nm_trace_only = false;
                }
                let t = state.nm_time_ms;
                if prev < 1_500 && t >= 1_500 {
                    let c = state.nm_cycle as u8;
                    state.nm_drift = alloc::vec![
                        (c.wrapping_mul(5).wrapping_add(1)) % 24,
                        (c.wrapping_mul(11).wrapping_add(7)) % 24,
                        (c.wrapping_mul(13).wrapping_add(3)) % 24,
                    ];
                    push_ledger(
                        state,
                        String::from("Found settings that have changed"),
                        &mut effects,
                    );
                }
                if prev < 5_000 && t >= 5_000 && !state.nm_trace_only {
                    state.nm_drift.clear();
                    push_ledger(
                        state,
                        String::from("Checked again, all 24 settings match"),
                        &mut effects,
                    );
                }
            }
        }
    }
    effects
}

fn apply_action(state: &mut SimState, action: RepoAction, effects: &mut Vec<EffectCommand>) {
    match action {
        RepoAction::HexCoreTurn => {
            state.hx_turn += 1;
            state.hx_cached_bytes += 412;
            push_ledger(
                state,
                format!(
                    "Turn {}, {} bytes reused from earlier",
                    state.hx_turn, state.hx_cached_bytes
                ),
                effects,
            );
        }
        RepoAction::HexCoreWarrant => {
            state.hx_warrant = String::from("verified");
            state.hx_facts_valid = true;
            push_ledger(
                state,
                String::from("Test failed before the fix and passed after it"),
                effects,
            );
        }
        RepoAction::HexCoreMutateDigest => {
            let tag = format!("{}{}", state.hx_digest, state.hx_turn);
            state.hx_digest = format!("{:08x}", fnv1a_32(tag.as_bytes()))[..6].into();
            state.hx_facts_valid = false;
            state.hx_warrant = String::from("invalidated");
            push_ledger(
                state,
                format!(
                    "Code changed ({}), so the old proof no longer counts",
                    state.hx_digest
                ),
                effects,
            );
        }
        RepoAction::MilieuRequestApproval => {
            state.ml_approval = String::from("pending");
            push_ledger(
                state,
                String::from("The assistant asked for approval"),
                effects,
            );
        }
        RepoAction::MilieuApprove => {
            if state.ml_approval == "pending" {
                state.ml_approval = String::from("approved");
                push_ledger(
                    state,
                    String::from("Approved, the assistant can carry on"),
                    effects,
                );
            } else {
                push_ledger(
                    state,
                    String::from("Nothing is waiting for approval"),
                    effects,
                );
            }
        }
        RepoAction::MilieuReplayVcr => {
            state.ml_vcr_playing = true;
            push_ledger(
                state,
                String::from("Playing back a recorded session"),
                effects,
            );
        }
        RepoAction::NomosInjectDrift => {
            state.nm_trace_only = false;
            state.nm_drift = alloc::vec![2, 7, 13, 19];
            state.nm_time_ms = 1_600;
            push_ledger(state, String::from("Changed 4 settings by hand"), effects);
        }
        RepoAction::NomosTrace => {
            state.nm_trace_only = true;
            state.nm_time_ms = 2_600;
            push_ledger(
                state,
                String::from("Checked only, nothing was touched"),
                effects,
            );
        }
        RepoAction::NomosEnforce => {
            if state.nm_drift.is_empty() {
                push_ledger(state, String::from("Nothing to fix"), effects);
            } else {
                state.nm_trace_only = false;
                state.nm_drift.clear();
                state.nm_time_ms = 5_100;
                push_ledger(state, String::from("Fixed, all 24 settings match"), effects);
            }
        }
        RepoAction::FabricToggleLink => {
            state.fb_link_cut = !state.fb_link_cut;
            let msg = if state.fb_link_cut {
                String::from("Connection lost, records are kept locally")
            } else {
                String::from("Connection back, sending what was kept")
            };
            push_ledger(state, msg, effects);
        }
        RepoAction::RealmsPublishCited => {
            state.rm_claims_a += 1;
            push_ledger(
                state,
                String::from("Claim accepted, it has a source"),
                effects,
            );
        }
        RepoAction::RealmsSubmitUncited => {
            state.rm_rejected += 1;
            push_ledger(
                state,
                String::from("Claim rejected, it has no source"),
                effects,
            );
        }
        RepoAction::RealmsCutEdition => {
            state.rm_edition_a += 1;
            push_ledger(
                state,
                format!(
                    "Published version {} of document A, document B is unchanged",
                    state.rm_edition_a
                ),
                effects,
            );
        }
        RepoAction::HephaestusWriteBundle => {
            state.hp_bundles += 1;
            let raw = format!("bundle-{}", state.hp_bundles);
            state.hp_digest = format!("{:08x}", fnv1a_32(raw.as_bytes()))[..6].into();
            push_ledger(
                state,
                format!("Saved new data as {}", state.hp_digest),
                effects,
            );
        }
        RepoAction::HephaestusRetryDigest => {
            state.hp_deduped += 1;
            push_ledger(
                state,
                format!(
                    "Already have {}, so nothing extra was stored",
                    state.hp_digest
                ),
                effects,
            );
        }
        RepoAction::HephaestusAttachVerdict => {
            state.hp_observations += 1;
            push_ledger(
                state,
                format!(
                    "Recorded check {} against {}, history is unchanged",
                    state.hp_observations, state.hp_commit_hash
                ),
                effects,
            );
        }
    }
}

fn push_ledger(state: &mut SimState, message: String, effects: &mut Vec<EffectCommand>) {
    let payload = format!("{}|{}", state.ledger_prev, message);
    let hash = format!("{:08x}", fnv1a_32(payload.as_bytes()));
    state.ledger_seq += 1;
    let entry = LedgerEntry {
        seq: state.ledger_seq,
        hash: hash.clone(),
        prev: state.ledger_prev.clone(),
        message,
    };
    state.ledger_prev = hash;
    state.ledger.insert(0, entry.clone());
    if state.ledger.len() > 24 {
        state.ledger.pop();
    }
    effects.push(EffectCommand::LedgerAppended(entry));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_projected_specs_validate() {
        let mut st = SimState::default();
        assert!(graph_ir::validate(&specs::pipe_spec(&st)).is_ok());
        for repo in MoiricRepo::ALL {
            st.repo = repo;
            assert!(
                graph_ir::validate(&specs::repo_spec(&st)).is_ok(),
                "{}",
                repo.slug()
            );
        }
    }

    #[test]
    fn nomos_enforce_is_idempotent_when_converged() {
        let mut st = SimState::default();
        let fx = step(&mut st, CoreInput::Action(RepoAction::NomosEnforce));
        assert_eq!(fx.len(), 1);
        let EffectCommand::LedgerAppended(entry) = &fx[0];
        assert!(entry.message.contains("Nothing to fix"));
    }

    #[test]
    fn hephaestus_verdict_keeps_commit_hash_unchanged() {
        let mut st = SimState::default();
        let before = st.hp_commit_hash.clone();
        step(
            &mut st,
            CoreInput::Action(RepoAction::HephaestusAttachVerdict),
        );
        assert_eq!(st.hp_commit_hash, before);
        assert_eq!(st.hp_observations, 2);
    }

    #[test]
    fn ledger_forms_hash_chain() {
        let mut st = SimState::default();
        step(&mut st, CoreInput::Action(RepoAction::HexCoreTurn));
        step(&mut st, CoreInput::Action(RepoAction::HexCoreWarrant));
        assert_eq!(st.ledger.len(), 2);
        assert_eq!(st.ledger[0].prev, st.ledger[1].hash);
    }
}
