//! Words on a canvas, in the same two typefaces as the page.

use super::{Ink, Pen};

const SANS: &str = "'Schibsted Grotesk', system-ui, sans-serif";
const MONO: &str = "'Inconsolata', ui-monospace, monospace";

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Pen<'_> {
    pub fn font(&self, size: f64, weight: u32) {
        self.c.set_font(&format!("{weight} {size}px {SANS}"));
    }

    pub fn mono(&self, size: f64) {
        self.c.set_font(&format!("500 {size}px {MONO}"));
    }

    /// Metadata, in the monospaced face.
    pub fn note(&self, s: &str, x: f64, y: f64, size: f64, ink: Ink, align: Align) {
        self.mono(size);
        self.write(s, x, y, ink, align);
    }

    pub fn width_of(&self, s: &str) -> f64 {
        self.c.measure_text(s).map_or(0.0, |m| m.width())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, s: &str, x: f64, y: f64, size: f64, weight: u32, ink: Ink, align: Align) {
        self.font(size, weight);
        self.write(s, x, y, ink, align);
    }

    fn write(&self, s: &str, x: f64, y: f64, ink: Ink, align: Align) {
        self.c.set_text_align(match align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
        });
        self.fill(ink);
        let _ = self.c.fill_text(s, x, y);
    }

    /// A name centered on the origin.
    pub fn words(&self, s: &str, y: f64, size: f64, ink: Ink) {
        self.text(s, 0.0, y, size, 600, ink, Align::Center);
    }

    pub fn label(&self, s: &str, x: f64, y: f64, size: f64) {
        self.text(s, x, y, size, 600, Ink::Text, Align::Center);
    }

    /// Text wrapped to `width` and centered on `y`.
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
}
