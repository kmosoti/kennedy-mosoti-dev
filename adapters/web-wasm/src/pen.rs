//! A small drawing kit for canvases, in the same line style as the site's SVG
//! artwork. Colors come from the design tokens, so scenes follow the theme.

mod figures;
mod maths;
mod text;

pub use figures::{Look, Mouth};
pub use maths::{approach, dist, ease, lerp, mix, pick, rnd};
pub use text::Align;

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::TAU;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, HtmlElement, Path2d, Window};

/// The width of an outline.
pub const LINE: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Text,
    Muted,
    Line,
    Canvas,
    Surface,
    /// The one tone used to fill shapes that aren't live.
    Fill,
    /// Whatever is happening now, or is switched on.
    Accent,
    /// The accent for marks too small to have an outline.
    AccentLine,
    OnAccent,
    Good,
    Bad,
    Duck,
    Glass,
}

/// Each ink's design token, in the order above.
const TOKENS: [&str; 13] = [
    "--ink",
    "--ink-muted",
    "--line",
    "--canvas",
    "--surface",
    "--fill",
    "--accent",
    "--accent-line",
    "--on-accent",
    "--ok",
    "--bad",
    "--duck",
    "--glass",
];

impl Ink {
    /// What to write on top of this color.
    pub fn text(self) -> Self {
        if self == Self::Accent {
            Self::OnAccent
        } else {
            Self::Text
        }
    }
}

#[derive(Default)]
pub struct Palette(Vec<String>);

impl Palette {
    /// Asks the browser what each token is in the current theme. It asks with
    /// an `<i>`, which the stylesheet keeps out of high-contrast mode.
    pub fn read(win: &Window, doc: &Document) -> Self {
        let Some(probe) = doc
            .create_element("i")
            .ok()
            .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        else {
            return Self::default();
        };
        let Some(body) = doc.body() else {
            return Self::default();
        };
        let _ = body.append_child(&probe);
        let colors = TOKENS
            .iter()
            .map(|token| {
                let _ = probe
                    .style()
                    .set_property("color", &format!("var({token})"));
                win.get_computed_style(&probe)
                    .ok()
                    .flatten()
                    .and_then(|s| s.get_property_value("color").ok())
                    .unwrap_or_default()
            })
            .collect();
        probe.remove();
        Self(colors)
    }

    fn get(&self, ink: Ink) -> &str {
        self.0.get(ink as usize).map_or("", String::as_str)
    }
}

/// A canvas that keeps its pixel size in step with its size on the page.
pub struct Surface {
    pub canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    pub w: f64,
    pub h: f64,
    dpr: f64,
}

impl Surface {
    pub fn by_id(doc: &Document, id: &str) -> Option<Self> {
        let canvas: HtmlCanvasElement = doc.get_element_by_id(id)?.dyn_into().ok()?;
        let ctx = canvas.get_context("2d").ok()??.dyn_into().ok()?;
        Some(Self {
            canvas,
            ctx,
            w: 0.0,
            h: 0.0,
            dpr: 0.0,
        })
    }

    /// Clears the canvas and returns a pen set to CSS pixels.
    pub fn begin<'a>(
        &mut self,
        win: &Window,
        pal: &'a Palette,
        paths: &'a Paths,
        last: bool,
    ) -> Pen<'a> {
        let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
        let w = f64::from(self.canvas.client_width());
        let h = f64::from(self.canvas.client_height());
        if (w, h, dpr) != (self.w, self.h, self.dpr) {
            (self.w, self.h, self.dpr) = (w, h, dpr);
            self.canvas.set_width((w * dpr) as u32);
            self.canvas.set_height((h * dpr) as u32);
        }
        let _ = self.ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        self.ctx.clear_rect(0.0, 0.0, w, h);
        self.ctx.set_line_cap("round");
        self.ctx.set_line_join("round");
        Pen {
            c: self.ctx.clone(),
            last,
            pal,
            paths,
        }
    }
}

#[derive(Default)]
pub struct Paths(RefCell<HashMap<&'static str, Path2d>>);

impl Paths {
    fn with(&self, d: &'static str, f: impl FnOnce(&Path2d)) {
        let mut cache = self.0.borrow_mut();
        if !cache.contains_key(d)
            && let Ok(p) = Path2d::new_with_path_string(d)
        {
            cache.insert(d, p);
        }
        if let Some(p) = cache.get(d) {
            f(p);
        }
    }
}

/// How one path in a drawing is painted.
#[derive(Clone, Copy)]
pub enum Part {
    /// Filled with a color, then outlined.
    Fill(Ink, &'static str),
    /// Outline only.
    Line(&'static str),
    /// Solid ink with no outline.
    Solid(&'static str),
}

pub struct Pen<'a> {
    pub c: CanvasRenderingContext2d,
    /// Nothing will be drawn after this until a visitor comes back.
    last: bool,
    pal: &'a Palette,
    paths: &'a Paths,
}

impl Pen<'_> {
    pub fn fill(&self, ink: Ink) {
        self.c.set_fill_style_str(self.pal.get(ink));
    }

    pub fn stroke(&self, ink: Ink, width: f64) {
        self.c.set_stroke_style_str(self.pal.get(ink));
        self.c.set_line_width(width);
    }

    pub fn alpha(&self, a: f64) {
        self.c.set_global_alpha(a.clamp(0.0, 1.0));
    }

    /// Draws with the origin moved to `(x, y)`, then scaled and turned.
    pub fn at(&self, x: f64, y: f64, scale: f64, turn: f64, draw: impl FnOnce()) {
        self.c.save();
        let _ = self.c.translate(x, y);
        let _ = self.c.rotate(turn);
        let _ = self.c.scale(scale, scale);
        draw();
        self.c.restore();
    }

    pub fn flip(&self) {
        let _ = self.c.scale(-1.0, 1.0);
    }

    /// A small symbol in one color, for use on top of another.
    pub fn symbol(&self, d: &'static str, ink: Ink) {
        self.paths.with(d, |p| {
            self.fill(ink);
            self.c.fill_with_path_2d(p);
        });
        self.path(d, ink, LINE);
    }

    pub fn art(&self, parts: &[Part]) {
        for part in parts {
            match *part {
                Part::Fill(ink, d) => self.paths.with(d, |p| {
                    self.fill(ink);
                    self.c.fill_with_path_2d(p);
                    self.stroke(Ink::Text, LINE);
                    self.c.stroke_with_path(p);
                }),
                Part::Line(d) => self.path(d, Ink::Text, LINE),
                Part::Solid(d) => self.paths.with(d, |p| {
                    self.fill(Ink::Text);
                    self.c.fill_with_path_2d(p);
                }),
            }
        }
    }

    pub fn path(&self, d: &'static str, ink: Ink, width: f64) {
        self.paths.with(d, |p| {
            self.stroke(ink, width);
            self.c.stroke_with_path(p);
        });
    }

    /// Traces a rounded box. Radii run clockwise from the top left.
    pub fn trace_box(&self, x: f64, y: f64, w: f64, h: f64, r: [f64; 4]) {
        let most = (w.min(h) / 2.0).max(0.0);
        let [a, b, c, d] = r.map(|v| v.min(most));
        let g = &self.c;
        g.begin_path();
        g.move_to(x + a, y);
        let _ = g.arc_to(x + w, y, x + w, y + h, b);
        let _ = g.arc_to(x + w, y + h, x, y + h, c);
        let _ = g.arc_to(x, y + h, x, y, d);
        let _ = g.arc_to(x, y, x + w, y, a);
        g.close_path();
    }

    pub fn panel(&self, x: f64, y: f64, w: f64, h: f64, r: f64, ink: Ink) {
        self.trace_box(x, y, w, h, [r; 4]);
        self.fill(ink);
        self.c.fill();
    }

    pub fn boxed(&self, x: f64, y: f64, w: f64, h: f64, r: f64, ink: Ink) {
        self.boxed_in(x, y, w, h, [r; 4], ink, ink.text());
    }

    #[allow(clippy::too_many_arguments)]
    pub fn boxed_in(&self, x: f64, y: f64, w: f64, h: f64, r: [f64; 4], ink: Ink, edge: Ink) {
        self.trace_box(x, y, w, h, r);
        self.fill(ink);
        self.c.fill();
        self.stroke(edge, LINE);
        self.c.stroke();
    }

    pub fn dot(&self, x: f64, y: f64, r: f64, ink: Ink) {
        self.c.begin_path();
        let _ = self.c.arc(x, y, r.max(0.0), 0.0, TAU);
        self.fill(ink);
        self.c.fill();
    }

    pub fn ring(&self, x: f64, y: f64, r: f64, ink: Ink) {
        self.dot(x, y, r, ink);
        self.stroke(ink.text(), LINE);
        self.c.stroke();
    }

    pub fn line(&self, points: &[(f64, f64)], ink: Ink, width: f64) {
        self.c.begin_path();
        for (i, (x, y)) in points.iter().enumerate() {
            if i == 0 {
                self.c.move_to(*x, *y);
            } else {
                self.c.line_to(*x, *y);
            }
        }
        self.stroke(ink, width);
        self.c.stroke();
    }

    pub fn dashes(&self, on: f64, off: f64) {
        let list = js_sys::Array::of2(&JsValue::from_f64(on), &JsValue::from_f64(off));
        let _ = self.c.set_line_dash(&list);
    }

    pub fn no_dashes(&self) {
        let _ = self.c.set_line_dash(&js_sys::Array::new());
    }

    pub fn curve(&self, from: (f64, f64), via: (f64, f64), to: (f64, f64), ink: Ink, width: f64) {
        self.c.begin_path();
        self.c.move_to(from.0, from.1);
        self.c.quadratic_curve_to(via.0, via.1, to.0, to.1);
        self.stroke(ink, width);
        self.c.stroke();
    }
}
