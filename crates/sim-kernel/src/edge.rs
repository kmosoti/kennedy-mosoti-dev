//! The parts of the server behind this site, and what each one does.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    You,
    Snoop,
    Door,
    Site,
    Recorder,
    Gardener,
    Undo,
}

impl Part {
    pub const ALL: [Self; 7] = [
        Self::You,
        Self::Snoop,
        Self::Door,
        Self::Site,
        Self::Recorder,
        Self::Gardener,
        Self::Undo,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::You => "You",
            Self::Snoop => "A snoop",
            Self::Door => "Front door",
            Self::Site => "The site",
            Self::Recorder => "Recorder",
            Self::Gardener => "Gardener",
            Self::Undo => "Undo button",
        }
    }

    pub fn explain(self) -> &'static str {
        match self {
            Self::You => "You ask for a page, and your browser opens an encrypted connection.",
            Self::Snoop => "Automated snoops try every website's door handle, all day long.",
            Self::Door => {
                "Caddy. It handles encryption, limits how fast anyone can knock, and turns snoops away before they reach the site."
            }
            Self::Site => {
                "A Rust server built with Axum and Leptos. It has no internet access of its own. The only way in is a private hatch from the front door."
            }
            Self::Recorder => {
                "FabricO11y. It keeps the notes on this machine. If it stops listening, the site carries on without it."
            }
            Self::Gardener => {
                "Nomos. Every 15 minutes it compares the server with the plan, and puts back anything that has drifted."
            }
            Self::Undo => {
                "A safety net. If the site isn't healthy two minutes after a change, the server goes back to the last version that worked."
            }
        }
    }
}
