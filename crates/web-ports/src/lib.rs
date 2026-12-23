#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use sim_kernel::MoiricRepo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceClass {
    Production,
    OperationalExposure,
    Independent,
    Prior,
    Education,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CitationRef {
    pub id: String,
    pub title: String,
    pub url: String,
    pub evidence: EvidenceClass,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrainRequest {
    pub question: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrainReply {
    pub answer: String,
    pub evidence: EvidenceClass,
    pub citations: Vec<CitationRef>,
}

pub trait CharacterBrain: Send + Sync {
    fn respond(&self, req: &BrainRequest) -> BrainReply;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoCard {
    pub repo: MoiricRepo,
    pub summary: String,
    pub boundary: String,
    pub evidence: EvidenceClass,
}

pub trait RepoCatalog: Send + Sync {
    fn list(&self) -> Vec<RepoCard>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TraceSite {
    Kennedy,
    Moiric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ViewportClass {
    Mobile,
    Tablet,
    Desktop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TraceKind {
    PageLoad {
        viewport: ViewportClass,
        theme: ThemeMode,
        reduced_motion: bool,
    },
    ThemeToggle {
        theme: ThemeMode,
    },
    RepoSelect {
        repo: MoiricRepo,
    },
    RepoAction {
        repo: MoiricRepo,
        action: String,
    },
    TerminalCmd {
        verb: String,
    },
    InspectIr {
        repo: MoiricRepo,
    },
    NavClick {
        target: String,
    },
}

impl TraceKind {
    pub fn operation_name(&self) -> &'static str {
        match self {
            Self::PageLoad { .. } => "ui.page_load",
            Self::ThemeToggle { .. } => "ui.theme_toggle",
            Self::RepoSelect { .. } => "ui.repo_select",
            Self::RepoAction { .. } => "ui.repo_action",
            Self::TerminalCmd { .. } => "ui.terminal_cmd",
            Self::InspectIr { .. } => "ui.inspect_ir",
            Self::NavClick { .. } => "ui.nav_click",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserTraceEvent {
    pub trace_id: String,
    pub site: TraceSite,
    pub event: TraceKind,
}

pub fn is_valid_trace_id(s: &str) -> bool {
    (8..=32).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_valid_token(s: &str, max_len: usize) -> bool {
    !s.is_empty()
        && s.len() <= max_len
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

fn is_valid_target(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

impl UserTraceEvent {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !is_valid_trace_id(&self.trace_id) {
            return Err("invalid trace_id");
        }
        match &self.event {
            TraceKind::RepoAction { action, .. } => {
                if !is_valid_token(action, 48) {
                    return Err("invalid action");
                }
            }
            TraceKind::TerminalCmd { verb } => {
                if !is_valid_token(verb, 48) {
                    return Err("invalid verb");
                }
            }
            TraceKind::NavClick { target } => {
                if !is_valid_target(target) {
                    return Err("invalid target");
                }
            }
            TraceKind::PageLoad { .. }
            | TraceKind::ThemeToggle { .. }
            | TraceKind::RepoSelect { .. }
            | TraceKind::InspectIr { .. } => {}
        }
        Ok(())
    }
}
