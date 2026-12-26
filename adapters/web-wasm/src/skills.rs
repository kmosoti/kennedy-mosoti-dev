//! The duck flies between the four planets in "Where I've been".

use crate::pen::dist;
use crate::stage::{Env, Scene, Stage, Tick, all, html, on_click_within};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement};

pub struct Skies {
    sky: HtmlElement,
    ship: HtmlElement,
    planets: Vec<HtmlElement>,
    panels: Vec<HtmlElement>,
    current: usize,
    at: Option<(f64, f64)>,
    v: (f64, f64),
    flying: bool,
}

pub fn wire(stage: &mut Stage, doc: &Document) {
    let (Some(sky), Some(ship)) = (html(doc, "sky"), html(doc, "ship")) else {
        return;
    };
    let planets = all(doc, "#sky [data-planet]");
    let scene = Rc::new(RefCell::new(Skies {
        current: planets
            .iter()
            .position(|p| p.get_attribute("aria-pressed").as_deref() == Some("true"))
            .unwrap_or_default(),
        panels: all(doc, "#skies [data-panel]"),
        planets,
        ship,
        sky: sky.clone(),
        at: None,
        v: (0.0, 0.0),
        flying: false,
    }));
    let s = Rc::clone(&scene);
    on_click_within(&sky, "[data-planet]", move |btn| {
        let mut s = s.borrow_mut();
        if let Some(i) = s
            .planets
            .iter()
            .position(|p| p.unchecked_ref::<web_sys::Element>() == &btn)
        {
            s.fly_to(i);
        }
    });
    stage.add(scene);
}

impl Skies {
    fn fly_to(&mut self, i: usize) {
        self.current = i;
        self.flying = true;
        for (i, planet) in self.planets.iter().enumerate() {
            let on = if i == self.current { "true" } else { "false" };
            let _ = planet.set_attribute("aria-pressed", on);
        }
        for (i, panel) in self.panels.iter().enumerate() {
            panel.set_hidden(i != self.current);
        }
    }
}

impl Scene for Skies {
    fn element(&self) -> &HtmlElement {
        &self.sky
    }

    fn busy(&self) -> bool {
        self.flying
    }

    fn frame(&mut self, env: &Env, tick: Tick) {
        let Some(planet) = self.planets.get(self.current) else {
            return;
        };
        let (sky, r) = (
            self.sky.get_bounding_client_rect(),
            planet.get_bounding_client_rect(),
        );
        let (w, h) = (
            f64::from(self.ship.offset_width()),
            f64::from(self.ship.offset_height()),
        );
        let goal = (
            r.left() - sky.left() + (r.width() - w) / 2.0,
            r.top() - sky.top() - h + 8.0,
        );
        let mut at = self.at.unwrap_or(goal);
        if self.flying && !env.calm {
            let (v, dt) = (&mut self.v, tick.dt);
            v.0 += ((goal.0 - at.0) * 26.0 - v.0 * 7.0) * dt;
            v.1 += ((goal.1 - at.1) * 26.0 - v.1 * 7.0) * dt;
            at = (at.0 + v.0 * dt, at.1 + v.1 * dt);
        }
        if !self.flying || env.calm || (dist(at, goal) < 0.5 && self.v.0.hypot(self.v.1) < 4.0) {
            (at, self.v, self.flying) = (goal, (0.0, 0.0), false);
        }
        self.at = Some(at);
        let facing = if self.v.0 < -20.0 { -1.0 } else { 1.0 };
        let tilt = (self.v.1 * 0.05).clamp(-25.0, 25.0);
        let style = self.ship.style();
        let _ = style.set_property(
            "transform",
            &format!(
                "translate({:.1}px,{:.1}px) scaleX({facing}) rotate({tilt:.1}deg)",
                at.0, at.1
            ),
        );
        let thrust = (self.v.0.hypot(self.v.1) / 220.0).min(1.5);
        let _ = style.set_property("--thrust", &format!("{thrust:.2}"));
    }
}
