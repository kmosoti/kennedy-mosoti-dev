//! The duck flies between the four planets in "Where I've been".

use crate::pen::lerp;
use crate::stage::{Env, Scene, Stage, all, html, on_click_within};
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
}

pub fn wire(stage: &mut Stage, doc: &Document) {
    let (Some(sky), Some(ship)) = (html(doc, "sky"), html(doc, "ship")) else {
        return;
    };
    let planets = all(doc, "#sky [data-planet]");
    let scene = Rc::new(RefCell::new(Skies {
        current: planets.len().saturating_sub(1),
        panels: all(doc, "#skies [data-panel]"),
        planets,
        ship,
        sky: sky.clone(),
        at: None,
        v: (0.0, 0.0),
    }));
    scene.borrow().show();
    let s = Rc::clone(&scene);
    on_click_within(&sky, "[data-planet]", move |btn| {
        let mut s = s.borrow_mut();
        if let Some(i) = s
            .planets
            .iter()
            .position(|p| p.unchecked_ref::<web_sys::Element>() == &btn)
        {
            s.current = i;
            s.show();
        }
    });
    stage.add(scene);
}

impl Skies {
    fn show(&self) {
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

    fn frame(&mut self, env: &Env, dt: f64, t: f64) {
        let Some(planet) = self.planets.get(self.current) else {
            return;
        };
        let (sky, r) = (
            self.sky.get_bounding_client_rect(),
            planet.get_bounding_client_rect(),
        );
        let goal = (
            r.left() - sky.left() + r.width() / 2.0 - 42.0,
            r.top() - sky.top() - 72.0,
        );
        let (mut x, mut y) = self.at.unwrap_or(goal);
        if env.calm {
            (x, y) = goal;
        } else {
            self.v.0 += ((goal.0 - x) * 26.0 - self.v.0 * 7.0) * dt;
            self.v.1 += ((goal.1 - y) * 26.0 - self.v.1 * 7.0) * dt;
            x += self.v.0 * dt;
            y += self.v.1 * dt;
        }
        self.at = Some((x, y));
        let facing = if self.v.0 < -20.0 { -1.0 } else { 1.0 };
        let bob = if env.calm { 0.0 } else { (t * 1.6).sin() * 5.0 };
        let tilt = (self.v.1 * 0.05).clamp(-25.0, 25.0);
        let style = self.ship.style();
        let _ = style.set_property(
            "transform",
            &format!(
                "translate({x:.1}px,{:.1}px) scaleX({facing}) rotate({tilt:.1}deg)",
                y + bob
            ),
        );
        let thrust = lerp(0.0, 1.0, self.v.0.hypot(self.v.1) / 220.0).min(1.5);
        let _ = style.set_property("--thrust", &format!("{thrust:.2}"));
    }
}
