use super::{Demo, Out, View};
use crate::diagram::{Plan, node};
use crate::pen::{Align, Ink, LINE, Pen, dist, ease, lerp, mix, pick};

const BLOCKS: usize = 6;

static PLAN: Plan = Plan {
    nodes: &[
        node('c', "Code change", "split up", 0.0, 0.5),
        node('i', "Index", "seen this before?", 0.5, 0.5),
        node('s', "Storage", "one copy each", 1.0, 0.0),
        node('l', "Check log", "add only", 1.0, 1.0),
    ],
    wires: &[('c', 'i'), ('i', 's'), ('i', 'l')],
    back: None,
};

/// A block on its way from the code to storage.
struct Moving {
    block: usize,
    from: usize,
    repeat: bool,
    p: f64,
}

pub struct Hephaestus {
    code: [usize; BLOCKS],
    wobble: [f64; BLOCKS],
    newest: usize,
    stored: Vec<usize>,
    moving: Vec<Moving>,
    saves: usize,
    checks: usize,
}

impl Default for Hephaestus {
    fn default() -> Self {
        Self {
            code: [0, 1, 2, 3, 4, 5],
            wobble: [0.0; BLOCKS],
            newest: BLOCKS - 1,
            stored: Vec::new(),
            moving: Vec::new(),
            saves: 0,
            checks: 0,
        }
    }
}

fn code_spot(i: usize, v: View) -> (f64, f64) {
    let i = i as f64;
    v.of((250.0 + i * 100.0, 92.0), (62.0 + i * 55.0, 84.0))
}

/// Oldest blocks scroll off once the shelf is full.
fn shelf_spot(i: usize, v: View) -> (f64, f64) {
    let cols = v.of(12, 7);
    let (c, r) = ((i % cols) as f64, (i / cols) as f64);
    v.of(
        (115.0 + c * 70.0, 268.0 + r * 66.0),
        (44.0 + c * 52.0, 252.0 + r * 52.0),
    )
}

impl Hephaestus {
    fn save(&mut self, out: &mut Out) {
        if !self.moving.is_empty() {
            return;
        }
        self.saves += 1;
        let mut new = 0;
        for (from, block) in self.code.into_iter().enumerate() {
            let repeat = self.stored.contains(&block);
            if !repeat {
                new += 1;
            }
            self.moving.push(Moving {
                block,
                from,
                repeat,
                p: -(from as f64) * 0.1,
            });
        }
        out.send("cis", Ink::Accent);
        out.say(match (new, BLOCKS - new) {
            (BLOCKS, _) => String::from("First save, so all six blocks are stored."),
            (0, _) => {
                String::from("Nothing new, so nothing stored. The most efficient thing it can do.")
            }
            (1, old) => format!("Only 1 new block stored. The other {old} were already there."),
            (n, 1) => format!("Only {n} new blocks stored. The other 1 was already there."),
            (n, old) => format!("Only {n} new blocks stored. The other {old} were already there."),
        });
    }

    fn edit(&mut self, i: usize, out: &mut Out) {
        self.newest += 1;
        self.code[i] = self.newest;
        self.wobble[i] = 1.0;
        out.say("One block changed. Now save it, and watch which ones move in.");
    }
}

impl Demo for Hephaestus {
    fn plan(&self) -> &'static Plan {
        &PLAN
    }

    fn opening(&self) -> &'static str {
        "Your code is six blocks. Save it, change one block, then save again."
    }

    fn actions(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("save", "Save this change"),
            ("edit", "Change a block"),
            ("check", "Add a check result"),
        ]
    }

    fn act(&mut self, act: &str, out: &mut Out) {
        match act {
            "save" => self.save(out),
            "edit" => self.edit(pick(BLOCKS), out),
            _ if self.saves == 0 => out.say("Save something first, then it can be checked."),
            _ => {
                self.checks += 1;
                out.send("il", Ink::Good);
                out.say(
                    "Check recorded beside the change. The change itself stays exactly the same.",
                );
            }
        }
    }

    fn hit(&self, p: (f64, f64), v: View) -> Option<usize> {
        (0..BLOCKS).find(|i| dist(p, code_spot(*i, v)) < v.of(44.0, 27.0))
    }

    fn click(&mut self, i: usize, out: &mut Out) {
        self.edit(i, out);
    }

    fn busy(&self) -> bool {
        !self.moving.is_empty() || self.wobble.iter().any(|w| *w > 0.0)
    }

    fn step(&mut self, dt: f64, v: View, _out: &mut Out) {
        for w in &mut self.wobble {
            *w = (*w - dt * 2.5).max(0.0);
        }
        for m in &mut self.moving {
            m.p += dt * if v.calm { 20.0 } else { 1.3 };
        }
        if !self.moving.is_empty() && self.moving.iter().all(|m| m.p >= 1.0) {
            for m in self.moving.drain(..) {
                if !m.repeat {
                    self.stored.push(m.block);
                }
            }
        }
    }

    fn draw(&self, pen: &Pen, v: View, _t: f64) {
        let (big, little) = v.of((76.0, 56.0), (48.0, 42.0));
        let mid = v.w / 2.0;
        pen.label(
            "Your code. Click a block to change it.",
            mid,
            v.of(34.0, 36.0),
            17.0,
        );
        for (i, block) in self.code.into_iter().enumerate() {
            let (x, y) = code_spot(i, v);
            let turn = (self.wobble[i] * 14.0).sin() * self.wobble[i] * 0.25;
            let unsaved = self.saves > 0 && !self.stored.contains(&block);
            let ink = if unsaved { Ink::Accent } else { Ink::Surface };
            pen.at(x, y, 1.0, turn, || draw_block(pen, block, big, ink));
        }
        if self.saves > 0 {
            let s = if self.saves == 1 { "" } else { "s" };
            let made = format!(
                "{} save{s} made, {} blocks in total",
                self.saves,
                self.saves * BLOCKS
            );
            let mut kept = format!("only {} stored", self.stored.len());
            if self.checks > 0 {
                kept.push_str(&format!(", checks: {}", self.checks));
            }
            let write = |s: &str, y: f64| {
                pen.note(s, mid, y, 17.0, Ink::Text, Align::Center);
            };
            if v.small {
                write(&made, 150.0);
                write(&kept, 172.0);
            } else {
                write(&format!("{made}, {kept}"), 180.0);
            }
        }
        let shelf = v.of(212.0, 200.0);
        pen.line(&[(20.0, shelf), (v.w - 20.0, shelf)], Ink::Text, LINE);
        if self.stored.is_empty() && self.moving.is_empty() {
            let note = "Storage is empty";
            pen.note(note, mid, 300.0, 17.0, Ink::Muted, Align::Center);
        }

        let room = v.of(24, 28);
        let arriving = self.moving.iter().filter(|m| !m.repeat).count();
        let skip = (self.stored.len() + arriving).saturating_sub(room);
        for (i, block) in self.stored.iter().skip(skip).enumerate() {
            let (x, y) = shelf_spot(i, v);
            pen.at(x, y, 1.0, 0.0, || {
                draw_block(pen, *block, little, Ink::Surface);
            });
        }
        let mut free = self.stored.len();
        for m in &self.moving {
            let slot = if m.repeat {
                self.stored.iter().position(|b| *b == m.block).unwrap_or(0)
            } else {
                free += 1;
                free - 1
            };
            if m.p < 0.0 {
                continue;
            }
            let e = ease(m.p);
            let to = shelf_spot(slot.saturating_sub(skip), v);
            let (x, y) = mix(code_spot(m.from, v), to, e);
            pen.alpha(if m.repeat { 1.0 - e * 0.9 } else { 1.0 });
            pen.at(x, y, 1.0, 0.0, || {
                let ink = if m.repeat { Ink::Surface } else { Ink::Accent };
                draw_block(pen, m.block, lerp(big, little, e), ink);
            });
            pen.alpha(1.0);
        }
    }
}

fn draw_block(pen: &Pen, block: usize, size: f64, ink: Ink) {
    const MARKS: [&str; 7] = [
        "M-14 -10h28M-14 2h18M-14 14h24",
        "M-14 14L0 -14L14 14Z",
        "M-14 0A14 14 0 1 1 14 0A14 14 0 1 1 -14 0Z",
        "M-14 -14L14 14M14 -14L-14 14",
        "M-14 0h28M0 -14v28",
        "M-16 8L-6 -8L6 8L16 -8",
        "M-12 -12h24v24h-24Z",
    ];
    pen.boxed(-size / 2.0, -size / 2.0, size, size, 4.0, ink);
    pen.at(0.0, 0.0, size / 60.0, 0.0, || {
        pen.path(MARKS[block % MARKS.len()], ink.text(), LINE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: View = View {
        small: false,
        w: 1000.0,
        calm: false,
    };

    fn save(d: &mut Hephaestus) {
        d.act("save", &mut Out::default());
        for _ in 0..60 {
            d.step(0.05, V, &mut Out::default());
        }
    }

    #[test]
    fn a_repeated_block_is_stored_once() {
        let mut d = Hephaestus::default();
        save(&mut d);
        save(&mut d);
        assert_eq!(d.stored.len(), 6);
        d.click(2, &mut Out::default());
        save(&mut d);
        assert_eq!(d.stored.len(), 7);
        assert_eq!(d.saves, 3);
    }
}
