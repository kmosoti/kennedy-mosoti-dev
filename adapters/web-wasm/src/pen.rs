//! A small drawing kit for canvases, in the same line style as the site's SVG
//! artwork. Colours come from the page's CSS, so scenes follow the theme.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, HtmlElement, Path2d, Window};

const FONT: &str = "'Schibsted Grotesk', system-ui, sans-serif";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Text,
    Bg,
    Muted,
    Good,
    Busy,
    Bad,
    Coral,
    Line,
    Panel,
    Glass,
    /// The rest are the same in both themes.
    Duck,
    Night,
    Paper,
}

const THEMED: [(Ink, &str); 10] = [
    (Ink::Text, "--text"),
    (Ink::Bg, "--bg"),
    (Ink::Muted, "--mut"),
    (Ink::Good, "--accent"),
    (Ink::Busy, "--studio"),
    (Ink::Bad, "--bad"),
    (Ink::Coral, "--coral"),
    (Ink::Line, "--line"),
    (Ink::Panel, "--panel"),
    (Ink::Glass, "--glass"),
];

#[derive(Default)]
pub struct Palette(Vec<String>);

impl Palette {
    /// Asks the browser what each CSS variable resolves to inside `scope`.
    pub fn read(win: &Window, doc: &Document, scope: &HtmlElement) -> Self {
        let Some(probe) = doc
            .create_element("i")
            .ok()
            .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        else {
            return Self::default();
        };
        let _ = scope.append_child(&probe);
        let colours = THEMED
            .iter()
            .map(|(_, var)| {
                let _ = probe.style().set_property("color", &format!("var({var})"));
                win.get_computed_style(&probe)
                    .ok()
                    .flatten()
                    .and_then(|s| s.get_property_value("color").ok())
                    .unwrap_or_default()
            })
            .collect();
        probe.remove();
        Self(colours)
    }

    fn get(&self, ink: Ink) -> &str {
        match ink {
            Ink::Duck => "#ffd21f",
            Ink::Night => "#17181a",
            Ink::Paper => "#ffffff",
            themed => self
                .0
                .get(themed as usize)
                .map_or("#17181a", String::as_str),
        }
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
    pub fn begin<'a>(&mut self, win: &Window, pal: &'a Palette, paths: &'a Paths) -> Pen<'a> {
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
    /// Filled with a colour, then outlined.
    Fill(Ink, &'static str),
    /// Outline only.
    Line(&'static str),
    /// Solid ink with no outline.
    Solid(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mouth {
    Happy,
    Sad,
    Oh,
    Flat,
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub const DUCK: &[Part] = &[
    Part::Fill(Ink::Glass, "M0 -56a56 56 0 1 1 -.1 0Z"),
    Part::Fill(
        Ink::Duck,
        "M-36 14C-36 2 -30 -2 -20 0C-10 2 -4 0 -4 -6A21 21 0 1 1 30 -4C36 4 34 34 6 36C-20 38 -36 32 -36 14Z",
    ),
    Part::Fill(
        Ink::Coral,
        "M32 -22C42 -24 46 -18 44 -14C40 -10 34 -10 31 -11Z",
    ),
    Part::Solid("M15.8 -22a3.2 3.2 0 1 0 6.4 0a3.2 3.2 0 1 0 -6.4 0Z"),
    Part::Line("M-18 14c8 10 22 8 26 -4"),
];

pub struct Pen<'a> {
    pub c: CanvasRenderingContext2d,
    pal: &'a Palette,
    paths: &'a Paths,
}

/// How a server looks at this moment.
#[derive(Clone, Copy)]
pub struct Look {
    pub mouth: Mouth,
    pub gaze: (f64, f64),
    pub lamp: Ink,
    pub t: f64,
    pub seed: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            mouth: Mouth::Happy,
            gaze: (0.0, 0.0),
            lamp: Ink::Good,
            t: 1.0,
            seed: 0.0,
        }
    }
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

    pub fn art(&self, parts: &[Part]) {
        for part in parts {
            match *part {
                Part::Fill(ink, d) => self.paths.with(d, |p| {
                    self.fill(ink);
                    self.c.fill_with_path_2d(p);
                    self.stroke(Ink::Text, 3.0);
                    self.c.stroke_with_path(p);
                }),
                Part::Line(d) => self.path(d, Ink::Text, 3.0),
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
        self.boxed_in(x, y, w, h, [r; 4], ink, Ink::Text);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn boxed_in(&self, x: f64, y: f64, w: f64, h: f64, r: [f64; 4], ink: Ink, edge: Ink) {
        self.trace_box(x, y, w, h, r);
        self.fill(ink);
        self.c.fill();
        self.stroke(edge, 3.0);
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
        self.stroke(Ink::Text, 3.0);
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

    pub fn font(&self, size: f64, weight: u32) {
        self.c.set_font(&format!("{weight} {size}px {FONT}"));
    }

    pub fn width_of(&self, s: &str) -> f64 {
        self.c.measure_text(s).map_or(0.0, |m| m.width())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, s: &str, x: f64, y: f64, size: f64, weight: u32, ink: Ink, align: Align) {
        self.font(size, weight);
        self.c.set_text_align(match align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
        });
        self.fill(ink);
        let _ = self.c.fill_text(s, x, y);
    }

    pub fn label(&self, s: &str, x: f64, y: f64, size: f64) {
        self.text(s, x, y, size, 600, Ink::Text, Align::Center);
    }

    /// Centred text, wrapped to `width` and centred on `y`.
    pub fn wrapped(&self, s: &str, y: f64, width: f64, size: f64, weight: u32, ink: Ink) {
        self.font(size, weight);
        let mut lines = vec![String::new()];
        for word in s.split(' ') {
            let Some(line) = lines.last_mut() else {
                return;
            };
            let longer = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && self.width_of(&longer) > width {
                lines.push(word.to_owned());
            } else {
                *line = longer;
            }
        }
        let step = size * 1.22;
        let top = y - step * (lines.len() - 1) as f64 / 2.0 + size * 0.34;
        for (i, line) in lines.iter().enumerate() {
            let at = top + i as f64 * step;
            self.text(line, 0.0, at, size, weight, ink, Align::Center);
        }
    }

    pub fn mouth(&self, mouth: Mouth, scale: f64, ink: Ink) {
        let (g, s) = (&self.c, scale);
        g.begin_path();
        match mouth {
            Mouth::Happy => {
                g.move_to(-5.0 * s, 0.0);
                g.quadratic_curve_to(0.0, 6.0 * s, 5.0 * s, 0.0);
            }
            Mouth::Sad => {
                g.move_to(-5.0 * s, 4.0 * s);
                g.quadratic_curve_to(0.0, -2.0 * s, 5.0 * s, 4.0 * s);
            }
            Mouth::Oh => {
                let _ = g.arc(0.0, 3.0 * s, 3.0 * s, 0.0, TAU);
            }
            Mouth::Flat => {
                g.move_to(-5.0 * s, 2.0 * s);
                g.line_to(5.0 * s, 2.0 * s);
            }
        }
        self.stroke(ink, 3.0);
        g.stroke();
    }

    /// Two eyes that blink now and then, centred on the origin.
    pub fn eyes(&self, apart: f64, size: f64, t: f64, ink: Ink) {
        let open = if t % 4.3 < 0.12 { size * 0.2 } else { size };
        self.fill(ink);
        for x in [-apart, apart] {
            self.c.begin_path();
            let _ = self.c.ellipse(x, 0.0, size, open, 0.0, 0.0, TAU);
            self.c.fill();
        }
    }

    pub fn closed_eyes(&self, apart: f64, size: f64, ink: Ink) {
        self.stroke(ink, 3.0);
        for x in [-apart, apart] {
            self.c.begin_path();
            let _ = self.c.arc(x, -2.0, size, 0.0, PI);
            self.c.stroke();
        }
    }

    /// A server standing on the origin.
    pub fn server(&self, w: f64, h: f64, look: Look) {
        self.boxed(-w / 2.0, -h, w, h, 5.0, Ink::Bg);
        let mut y = -h + 37.0;
        let mut i = 0.0;
        while y < -7.0 {
            self.line(&[(-w / 2.0 + 8.0, y), (w / 2.0 - 18.0, y)], Ink::Text, 3.0);
            let off = look.lamp == Ink::Good && (look.t * 0.7 + i * 0.37 + look.seed) % 4.0 > 3.4;
            self.alpha(if off { 0.2 } else { 1.0 });
            self.dot(w / 2.0 - 9.0, y, 2.7, look.lamp);
            self.alpha(1.0);
            y += 11.0;
            i += 1.0;
        }
        let (gx, gy) = look.gaze;
        self.at(gx, -h + 13.0 + gy, 1.0, 0.0, || {
            self.eyes(7.0, 2.4, look.t + look.seed, Ink::Text);
        });
        self.at(gx * 0.5, -h + 19.0 + gy * 0.4, 1.0, 0.0, || {
            self.mouth(look.mouth, 1.0, Ink::Text);
        });
    }

    /// A robot standing on the origin. `arm` runs from 0 (down) to 1 (up).
    pub fn robot(&self, mouth: Mouth, t: f64, arm: f64) {
        self.line(&[(0.0, -92.0), (0.0, -106.0)], Ink::Text, 3.0);
        self.ring(0.0, -110.0, 5.0, Ink::Coral);
        self.boxed(-24.0, -92.0, 48.0, 40.0, 12.0, Ink::Duck);
        self.at(0.0, -76.0, 1.0, 0.0, || self.eyes(9.0, 3.0, t, Ink::Night));
        self.at(0.0, -66.0, 1.0, 0.0, || {
            self.mouth(mouth, 1.0, Ink::Night);
        });
        self.boxed(-18.0, -50.0, 36.0, 34.0, 8.0, Ink::Bg);
        self.line(&[(18.0, -42.0), (32.0, -36.0 - arm * 26.0)], Ink::Text, 3.0);
        self.line(&[(-18.0, -42.0), (-30.0, -30.0)], Ink::Text, 3.0);
        self.ring(-10.0, -7.0, 7.0, Ink::Bg);
        self.ring(10.0, -7.0, 7.0, Ink::Bg);
    }

    pub fn letter(&self, x: f64, y: f64, w: f64, h: f64, ink: Ink) {
        self.fill(ink);
        self.c.fill_rect(x - w / 2.0, y - h / 2.0, w, h);
        self.stroke(Ink::Night, 2.0);
        self.c.stroke_rect(x - w / 2.0, y - h / 2.0, w, h);
        let top = y - h / 2.0;
        let flap = [(x - w / 2.0, top), (x, y + 1.0), (x + w / 2.0, top)];
        self.line(&flap, Ink::Night, 2.0);
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn mix(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}

/// Eases a 0 to 1 value in and out.
pub fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The share of the way to move this frame when closing in at `rate` per second.
pub fn approach(rate: f64, dt: f64) -> f64 {
    1.0 - (-rate * dt).exp()
}

pub fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

pub fn rnd(a: f64, b: f64) -> f64 {
    a + js_sys::Math::random() * (b - a)
}

pub fn pick(len: usize) -> usize {
    ((js_sys::Math::random() * len as f64) as usize).min(len.saturating_sub(1))
}
