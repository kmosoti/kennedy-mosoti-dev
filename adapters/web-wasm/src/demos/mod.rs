//! One small interactive scene per project.

mod fabrico11y;
mod hephaestus;
mod hexcore;
mod milieu;
mod nomos;
mod realms;

use crate::diagram::Plan;
use crate::pen::{Ink, Pen};
use sim_kernel::MoiricRepo;
use std::borrow::Cow;

#[derive(Debug, Clone, Copy)]
pub struct View {
    pub small: bool,
    pub w: f64,
    pub calm: bool,
}

impl View {
    /// Picks between the wide layout and the tall one.
    pub fn of<T>(self, wide: T, narrow: T) -> T {
        if self.small { narrow } else { wide }
    }
}

/// What a demo wants the page around it to do.
#[derive(Default)]
pub struct Out {
    pub news: Option<Cow<'static, str>>,
    pub sends: Vec<(&'static str, Ink)>,
    pub cut: Option<Option<(char, char)>>,
    pub active: Option<Option<char>>,
}

impl Out {
    pub fn say(&mut self, text: impl Into<Cow<'static, str>>) {
        self.news = Some(text.into());
    }

    pub fn send(&mut self, route: &'static str, ink: Ink) {
        self.sends.push((route, ink));
    }
}

pub trait Demo {
    fn plan(&self) -> &'static Plan;
    fn opening(&self) -> &'static str;
    /// Each button's name and label.
    fn actions(&self) -> Vec<(&'static str, &'static str)>;
    fn act(&mut self, act: &str, out: &mut Out);
    /// What can be clicked in the drawing at `p`, if anything.
    fn hit(&self, _p: (f64, f64), _v: View) -> Option<usize> {
        None
    }
    fn click(&mut self, _i: usize, _out: &mut Out) {}
    /// Whether something the visitor set off is still playing out.
    fn busy(&self) -> bool;
    fn step(&mut self, dt: f64, v: View, out: &mut Out);
    fn draw(&self, pen: &Pen, v: View, t: f64);
}

pub fn open(repo: MoiricRepo) -> Box<dyn Demo> {
    match repo {
        MoiricRepo::HexCore => Box::new(hexcore::HexCore::default()),
        MoiricRepo::Milieu => Box::new(milieu::Milieu::default()),
        MoiricRepo::Nomos => Box::new(nomos::Nomos::default()),
        MoiricRepo::FabricO11y => Box::new(fabrico11y::FabricO11y::default()),
        MoiricRepo::Realms => Box::new(realms::Realms::default()),
        MoiricRepo::Hephaestus => Box::new(hephaestus::Hephaestus::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_diagram_only_wires_up_boxes_it_has() {
        for repo in MoiricRepo::ALL {
            let demo = open(repo);
            let plan = demo.plan();
            let known = |k: char| plan.nodes.iter().any(|n| n.key == k);
            for (a, b) in plan.wires.iter().copied().chain(plan.back) {
                assert!(known(a) && known(b), "{}: {a}{b}", repo.name());
            }
        }
    }

    #[test]
    fn every_diagram_has_a_way_through() {
        for repo in MoiricRepo::ALL {
            assert!(open(repo).plan().route().len() > 2, "{}", repo.name());
        }
    }

    #[test]
    fn nothing_is_going_on_until_a_visitor_starts_it() {
        for repo in MoiricRepo::ALL {
            assert!(!open(repo).busy(), "{}", repo.name());
        }
    }

    #[test]
    fn button_names_are_valid_trace_tokens() {
        for repo in MoiricRepo::ALL {
            for (act, _) in open(repo).actions() {
                assert!(act.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
            }
        }
    }
}
