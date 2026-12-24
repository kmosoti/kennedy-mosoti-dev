//! Line drawings, built as SVG strings at render time. They use the CSS
//! variables from `css.rs`, so one drawing serves both colour schemes.

/// A small server with a face. The origin is the middle of its base.
fn server(w: f32, h: f32, mood: Mood) -> String {
    let left = -w / 2.0;
    let slots = ((h - 34.0) / 11.0).max(0.0) as usize;
    let mut out = format!(
        "<rect class=\"body\" x=\"{left}\" y=\"{}\" width=\"{w}\" height=\"{h}\" rx=\"5\"/>",
        -h
    );
    for i in 0..slots {
        let y = -h + 36.0 + i as f32 * 11.0;
        out.push_str(&format!(
            "<path d=\"M{} {y}H{}\"/><circle class=\"lamp\" style=\"--n:{i}\" cx=\"{}\" cy=\"{y}\" r=\"2.6\"/>",
            left + 8.0,
            w / 2.0 - 18.0,
            w / 2.0 - 9.0
        ));
    }
    let eye = -h + 13.0;
    out.push_str(&format!(
        "<g class=\"dot\"><circle cx=\"-7\" cy=\"{eye}\" r=\"2\"/><circle cx=\"7\" cy=\"{eye}\" r=\"2\"/></g>"
    ));
    let mouth = eye + 5.0;
    out.push_str(&match mood {
        Mood::Happy => format!("<path d=\"M-5 {mouth}q5 6 10 0\"/>"),
        Mood::Unsure => format!("<path d=\"M-5 {}q3 -4 5 0t5 0\"/>", mouth + 3.0),
    });
    out
}

#[derive(Clone, Copy)]
enum Mood {
    Happy,
    Unsure,
}

/// A rubber duck in a glass helmet, centred on the origin, about 120 across.
const DUCK: &str = r#"<g class="duck">
<path class="glass" d="M0 -56a56 56 0 1 1 -.1 0Z"/>
<path class="feather" d="M-36 14C-36 2 -30 -2 -20 0C-10 2 -4 0 -4 -6A21 21 0 1 1 30 -4C36 4 34 34 6 36C-20 38 -36 32 -36 14Z"/>
<path class="beak" d="M32 -22C42 -24 46 -18 44 -14C40 -10 34 -10 31 -11Z"/>
<circle class="ink" cx="19" cy="-22" r="3.2"/>
<path d="M-18 14c8 10 22 8 26 -4"/>
<path class="glint" d="M-40 -18a44 44 0 0 1 20 -22"/>
</g>"#;

/// An astronaut, feet at the origin, watering whatever is to the right.
const CARETAKER: &str = r#"<path class="body" d="M-15 -4v-22h11v22ZM4 -4v-22h11v22Z"/>
<path class="body" d="M-20 -68h40a5 5 0 0 1 5 5v32a7 7 0 0 1 -7 7h-36a7 7 0 0 1 -7 -7v-32a5 5 0 0 1 5 -5Z"/>
<path class="body" d="M14 -60l28 12l-4 10l-28 -10Z"/>
<circle class="body" cx="0" cy="-86" r="24"/>
<path class="visor" d="M-12 -94h26a6 6 0 0 1 6 6v6a6 6 0 0 1 -6 6h-26Z"/>
<path class="glint" d="M8 -89h6"/>
<path class="can" d="M38 -56h22v22h-22ZM60 -40l16 -14M42 -56a8 8 0 0 1 14 0"/>
<path class="drops" d="M80 -50l3 8M88 -48l3 9M78 -36l3 8M88 -32l2 8"/>"#;

const TEAPOT: &str = r#"<path class="body" d="M-26 -34h40c12 16 6 34 -4 34h-32c-10 0 -16 -18 -4 -34Z"/>
<path d="M17 -22C30 -22 26 -36 38 -38M-30 -26c-16 -4 -16 18 0 16M-22 -34q16 -14 32 0M-6 -42v-4"/>
<path class="steam" d="M40 -46q-4 -6 0 -11t0 -11"/>"#;

const SCENE_W: f32 = 1440.0;
const SCENE_H: f32 = 330.0;

/// Height and slope of the planet's surface at `x`.
fn ground(x: f32) -> (f32, f32) {
    const EDGE: f32 = 300.0;
    const RISE: f32 = 320.0;
    let t = x / SCENE_W;
    let y = EDGE - RISE * t * (1.0 - t);
    let slope = -RISE * (1.0 - 2.0 * t) / SCENE_W;
    (y, slope.atan().to_degrees())
}

fn on_ground(x: f32, scale: f32, drawing: &str) -> String {
    let (y, tilt) = ground(x);
    format!(
        "<g transform=\"translate({x} {:.1}) rotate({tilt:.1}) scale({scale})\">{drawing}</g>",
        y + 3.0
    )
}

fn stars(points: &[(f32, f32)]) -> String {
    points
        .iter()
        .enumerate()
        .map(|(i, (x, y))| {
            format!(
                "<path class=\"star\" style=\"--n:{}\" d=\"M{x} {}v12M{} {y}h12\"/>",
                i % 4,
                y - 6.0,
                x - 6.0
            )
        })
        .collect()
}

/// The small planet of servers at the foot of the hero.
pub fn planet_scene() -> String {
    let mut out = format!(
        "<svg class=\"art\" viewBox=\"0 0 {SCENE_W} {SCENE_H}\" preserveAspectRatio=\"xMidYMax slice\" role=\"img\" aria-label=\"An astronaut watering a small planet of smiling servers while a rubber duck in a space helmet floats past\">"
    );
    out.push_str(&stars(&[
        (90.0, 80.0),
        (250.0, 150.0),
        (420.0, 60.0),
        (585.0, 110.0),
        (720.0, 40.0),
        (1010.0, 130.0),
        (1190.0, 40.0),
        (1370.0, 130.0),
    ]));
    out.push_str("<g class=\"float slow\"><g transform=\"translate(1240 118)\"><circle class=\"moon\" r=\"40\"/><path d=\"M-39 -10C-88 8 -84 30 -20 20C44 10 92 -18 78 -30C70 -36 54 -32 37 -20\"/><path d=\"M-14 -20h10M8 8h12M-20 4h6\"/></g></g>");
    out.push_str(&format!("<g transform=\"translate(880 78) scale(.95)\"><g class=\"float\" transform=\"rotate(-12)\">{DUCK}</g></g>"));
    out.push_str("<path class=\"planet\" d=\"M-10 340V300H0Q720 140 1440 300H1450V340Z\"/>");
    for (x, w, h, mood) in [
        (110.0, 54.0, 66.0, Mood::Happy),
        (205.0, 46.0, 98.0, Mood::Happy),
        (330.0, 62.0, 78.0, Mood::Happy),
        (430.0, 46.0, 122.0, Mood::Happy),
        (520.0, 54.0, 62.0, Mood::Happy),
        (752.0, 42.0, 42.0, Mood::Happy),
        (985.0, 50.0, 110.0, Mood::Happy),
        (1062.0, 60.0, 70.0, Mood::Happy),
        (1190.0, 48.0, 98.0, Mood::Happy),
        (1310.0, 58.0, 66.0, Mood::Happy),
    ] {
        out.push_str(&on_ground(x, 1.0, &server(w, h, mood)));
    }
    out.push_str(&on_ground(640.0, 1.0, CARETAKER));
    out.push_str(&on_ground(850.0, 0.9, TEAPOT));
    out.push_str("</svg>");
    out
}

/// A server that has come loose without telling anyone.
pub fn drifting_server() -> String {
    format!(
        "<svg class=\"art drifting\" viewBox=\"0 0 440 280\" role=\"img\" aria-label=\"A server floating away with its cable unplugged, saying: I'm fine\">{}<g class=\"float\"><g transform=\"translate(170 226) rotate(-14) scale(1.7)\">{}<path d=\"M0 0C2 20 -26 14 -22 28S-60 30 -66 22\"/><path class=\"body\" d=\"M-78 14l12 4l-3 11l-12 -4Z\"/></g><path class=\"body\" d=\"M262 46h112a14 14 0 0 1 14 14v26a14 14 0 0 1 -14 14h-84l-26 20l6 -20h-8a14 14 0 0 1 -14 -14v-26a14 14 0 0 1 14 -14Z\"/><text x=\"318\" y=\"81\" text-anchor=\"middle\">I'm fine.</text></g></svg>",
        stars(&[(40.0, 60.0), (400.0, 190.0), (330.0, 250.0), (110.0, 24.0)]),
        server(58.0, 96.0, Mood::Unsure)
    )
}

/// A row of identical small servers, used to count machines.
pub fn server_row(count: usize) -> String {
    let one = format!(
        "<svg class=\"art unit\" viewBox=\"-22 -43 44 46\" aria-hidden=\"true\">{}</svg>",
        server(38.0, 40.0, Mood::Happy)
    );
    one.repeat(count)
}

pub fn duck() -> String {
    format!(
        "<svg class=\"art duck-solo\" viewBox=\"-62 -62 124 124\" aria-hidden=\"true\">{DUCK}</svg>"
    )
}

pub fn teapot() -> String {
    format!("<svg class=\"art\" viewBox=\"-46 -72 92 74\" aria-hidden=\"true\">{TEAPOT}</svg>")
}

/// The duck in flight. The page stretches the flame through `--thrust`.
pub fn ship() -> String {
    format!(
        "<svg class=\"art\" viewBox=\"-60 -60 120 120\"><path class=\"can flame\" d=\"M-44 -14L-84 0L-44 14Z\"/>{DUCK}</svg>"
    )
}

/// The four fields on the map of skills.
pub fn field_planet(index: usize) -> String {
    let drawing = match index % 4 {
        0 => {
            "<circle class=\"body\" cx=\"60\" cy=\"60\" r=\"42\"/><path d=\"M24 40h52M20 62h40M32 84h54\"/>"
        }
        1 => {
            "<circle class=\"can\" cx=\"60\" cy=\"60\" r=\"38\"/><path d=\"M23 52C-24 70 -6 92 42 82C104 72 150 44 134 32C126 26 110 30 95 42\"/>"
        }
        2 => {
            "<circle class=\"body\" cx=\"60\" cy=\"60\" r=\"42\"/><circle class=\"feather\" cx=\"60\" cy=\"60\" r=\"21\"/><circle class=\"ink\" cx=\"60\" cy=\"60\" r=\"8\"/>"
        }
        _ => {
            "<circle class=\"feather\" cx=\"60\" cy=\"60\" r=\"40\"/><path d=\"M46 52v3M74 52v3M46 70q14 12 28 0M60 20V6\"/><circle class=\"can\" cx=\"60\" cy=\"3\" r=\"6\"/>"
        }
    };
    format!("<svg class=\"art\" viewBox=\"0 0 120 120\" aria-hidden=\"true\">{drawing}</svg>")
}

/// One planet per project, so the list reads as a small solar system.
pub fn planet(index: usize) -> String {
    let detail = match index % 6 {
        0 => "<path d=\"M-9 -6h7M2 4h8\"/>",
        1 => "<path d=\"M-15 3C-28 10 -24 14 -6 9C12 4 28 -7 23 -11C21 -13 18 -11 14 -8\"/>",
        2 => "<path d=\"M-14 -5h28M-15 3h30\"/>",
        3 => "<circle cx=\"-5\" cy=\"-4\" r=\"3\"/><circle cx=\"5\" cy=\"5\" r=\"4\"/>",
        4 => "<path d=\"M0 -15v-7M0 -22h8v5h-8\"/>",
        _ => "<circle class=\"body\" cx=\"16\" cy=\"-12\" r=\"5\"/><path d=\"M-8 5q8 7 14 0\"/>",
    };
    format!(
        "<svg class=\"art orb orb{}\" viewBox=\"-28 -25 56 44\" aria-hidden=\"true\"><circle class=\"moon\" r=\"15\"/>{detail}</svg>",
        index % 6
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counted_rows_draw_one_server_per_machine() {
        assert_eq!(server_row(14).matches("<svg").count(), 14);
    }

    #[test]
    fn the_planet_is_highest_in_the_middle_and_level_there() {
        let (mid, tilt) = ground(SCENE_W / 2.0);
        assert!(mid < ground(0.0).0 && tilt.abs() < 0.01);
    }
}
