//! The design rules, checked against the stylesheet that ships: one place for
//! color, readable contrast in both themes, one type ratio, an 8px grid,
//! corners that nest, and motion that only moves transform and opacity.

use std::{fs, path::Path};

use web_ui::css::{NO_SCRIPT, SITE_CSS, TOKENS_CSS};

struct Declaration {
    /// Every selector and at-rule around it, outermost first.
    scope: Vec<String>,
    name: String,
    value: String,
}

impl Declaration {
    fn inside(&self, part: &str) -> bool {
        self.scope.iter().any(|s| s.contains(part))
    }
}

fn declarations(css: &str) -> Vec<Declaration> {
    let mut plain = String::new();
    let mut rest = css;
    while let Some((before, comment)) = rest.split_once("/*") {
        plain.push_str(before);
        rest = comment.split_once("*/").expect("comments are closed").1;
    }
    plain.push_str(rest);

    let (mut scope, mut found, mut text) = (Vec::new(), Vec::new(), String::new());
    for c in plain.chars() {
        if !"{};".contains(c) {
            text.push(c);
            continue;
        }
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        text.clear();
        if c == '{' {
            scope.push(words);
            continue;
        }
        if let Some((name, value)) = words.split_once(':') {
            found.push(Declaration {
                scope: scope.clone(),
                name: name.trim().to_owned(),
                value: value.trim().to_owned(),
            });
        }
        if c == '}' {
            scope.pop().expect("braces match");
        }
    }
    assert!(scope.is_empty(), "braces match");
    found
}

fn stylesheet() -> Vec<Declaration> {
    let mut all = declarations(SITE_CSS);
    all.extend(declarations(NO_SCRIPT));
    all
}

/// What the light theme changes. It must not outrank `:root`, or it would undo
/// the high-contrast settings.
const LIGHT: &str = ":root:where([data-theme='light'])";

/// A token's value under one selector, before any media query changes it.
fn token_in(selector: &str, name: &str) -> Option<String> {
    declarations(TOKENS_CSS)
        .into_iter()
        .find(|d| d.name == name && d.scope == ["@layer tokens", selector])
        .map(|d| d.value)
}

fn token(name: &str) -> String {
    token_in(":root", name).unwrap_or_else(|| panic!("{name} is a token"))
}

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Light,
    Dark,
}
const THEMES: [Theme; 2] = [Theme::Light, Theme::Dark];

#[derive(Clone, Copy)]
struct Oklch {
    l: f64,
    c: f64,
    h: f64,
    alpha: f64,
}

fn color(name: &str, theme: Theme) -> Oklch {
    let changed = match theme {
        Theme::Light => token_in(LIGHT, name),
        Theme::Dark => None,
    };
    let value = changed.unwrap_or_else(|| token(name));
    let parts = value
        .strip_prefix("oklch(")
        .and_then(|v| v.strip_suffix(')'))
        .unwrap_or_else(|| panic!("{name} is written in oklch: {value}"));
    let (parts, alpha) = parts.split_once(" / ").unwrap_or((parts, "1"));
    let number = |n: &str| n.parse::<f64>().expect("a number");
    let mut lch = parts.split(' ').map(number);
    let mut next = || lch.next().expect("lightness, chroma and hue");
    Oklch {
        l: next(),
        c: next(),
        h: next(),
        alpha: number(alpha),
    }
}

fn linear_rgb(color: Oklch) -> [f64; 3] {
    let (sin, cos) = color.h.to_radians().sin_cos();
    let (a, b) = (color.c * cos, color.c * sin);
    let l = (color.l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (color.l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (color.l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
    ]
}

/// The WCAG 2 contrast ratio.
fn contrast(a: Oklch, b: Oklch) -> f64 {
    let luminance = |color| {
        let [r, g, b] = linear_rgb(color);
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    let (a, b) = (luminance(a), luminance(b));
    a.max(b) / a.min(b)
}

const COLORS: [&str; 16] = [
    "--canvas",
    "--surface",
    "--raised",
    "--ink",
    "--ink-muted",
    "--hairline",
    "--highlight",
    "--line",
    "--accent",
    "--accent-line",
    "--on-accent",
    "--ok",
    "--bad",
    "--fill",
    "--duck",
    "--glass",
];

#[test]
fn lightness_stays_inside_the_brief() {
    for (name, light, dark) in [
        ("--canvas", 0.96..=0.98, 0.14..=0.16),
        ("--surface", 0.99..=0.99, 0.19..=0.21),
        ("--ink", 0.20..=0.20, 0.90..=0.90),
        ("--ink-muted", 0.45..=0.45, 0.68..=0.68),
    ] {
        assert!(light.contains(&color(name, Theme::Light).l), "{name} light");
        assert!(dark.contains(&color(name, Theme::Dark).l), "{name} dark");
    }
    for theme in THEMES {
        assert_eq!(color("--hairline", theme).alpha, 0.08);
        assert_eq!(color("--highlight", theme).alpha, 0.06);
    }
}

#[test]
fn every_color_fits_in_srgb() {
    for d in declarations(TOKENS_CSS).iter().filter(|d| d.inside(LIGHT)) {
        let known = d.name == "color-scheme" || COLORS.contains(&d.name.as_str());
        assert!(known, "{} is only set in the light theme", d.name);
    }
    for (name, theme) in COLORS.iter().flat_map(|n| THEMES.map(|t| (n, t))) {
        for part in linear_rgb(color(name, theme)) {
            assert!((-0.001..=1.001).contains(&part), "{name} is clipped");
        }
    }
}

#[test]
fn both_themes_pass_wcag_aa() {
    let grounds = ["--canvas", "--surface", "--raised"];
    let text = ["--ink", "--ink-muted"].map(|ink| (ink, &grounds[..], 4.5));
    let marks = ["--line", "--ok", "--bad"].map(|mark| (mark, &grounds[..2], 3.0));
    let others = [
        ("--on-accent", &["--accent"][..], 4.5),
        // The terminal's error messages.
        ("--bad", &["--surface"][..], 4.5),
        // Focus rings and the bar beside whatever is selected.
        ("--accent-line", &grounds[..], 3.0),
    ];
    for (front, backs, least) in text.into_iter().chain(marks).chain(others) {
        for (back, theme) in backs.iter().flat_map(|b| THEMES.map(|t| (b, t))) {
            let ratio = contrast(color(front, theme), color(back, theme));
            assert!(ratio >= least, "{front} on {back} is {ratio:.2}:1");
        }
    }
}

#[test]
fn only_the_tokens_name_a_color() {
    let literal = |text: &str| {
        let hex = text.split('#').skip(1).any(|after| {
            let word = after.split(|c: char| !c.is_ascii_alphanumeric()).next();
            word.is_some_and(|w| {
                matches!(w.len(), 3 | 4 | 6 | 8) && w.chars().all(|c| c.is_ascii_hexdigit())
            })
        });
        hex || ["rgb(", "rgba(", "hsl(", "oklch(", "color-mix("]
            .iter()
            .any(|name| text.contains(name))
    };
    for d in stylesheet().iter().filter(|d| !d.inside("@layer tokens")) {
        assert!(!literal(&d.value), "{}: {}", d.name, d.value);
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut folders = vec![here.join("src"), here.join("../web-wasm/src")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("a source folder") {
            let path = entry.expect("a file").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let source = fs::read_to_string(&path).expect("readable");
                // css.rs is what looks a token up by name.
                let named = literal(&source) && !path.ends_with("css.rs");
                assert!(!named, "{} names a color", path.display());
            }
        }
    }
}

#[test]
fn spacing_sits_on_the_8px_grid() {
    assert_eq!(token("--space-micro"), "4px");
    for step in [1, 2, 3, 4, 5, 6, 8, 12] {
        assert_eq!(token(&format!("--space-{step}")), format!("{}px", step * 8));
    }
    for d in stylesheet() {
        let spaced = ["padding", "margin", "gap", "row-gap", "column-gap"]
            .iter()
            .any(|p| d.name == *p || d.name.starts_with(&format!("{p}-")));
        if !spaced {
            continue;
        }
        // A bare number only scales a token. 1px makes up for a border.
        let raw = d
            .value
            .split([' ', '(', ')', ','])
            .filter(|w| w.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.'))
            .filter(|w| !w.starts_with("--") && *w != "-" && *w != "1px")
            .find(|w| w.parse::<f64>().is_err());
        assert!(raw.is_none(), "{:?} {}: {}", d.scope, d.name, d.value);
    }
}

#[test]
fn type_follows_one_scale() {
    assert_eq!(token("--ratio"), "1.25");
    assert_eq!(token("--tight"), "-0.02em");
    assert_eq!(token("--text-sm"), "calc(var(--text-md) / var(--ratio))");
    let sizes = ["md", "lg", "xl", "2xl", "3xl", "4xl", "5xl"];
    for pair in sizes.windows(2) {
        assert_eq!(
            token(&format!("--text-{}", pair[1])),
            format!("calc(var(--text-{}) * var(--ratio))", pair[0])
        );
    }
    for d in stylesheet() {
        let from_scale = ["inherit", "var(--text-", "var(--display)", "var(--title)"]
            .iter()
            .any(|size| d.value.contains(size));
        let sized = d.name == "font" || d.name == "font-size";
        assert!(!sized || from_scale, "{:?} {}", d.scope, d.value);
        // A size on the root element would change what every rem means.
        let on_root = d.scope.last().is_some_and(|s| s == "html" || s == ":root");
        assert!(!sized || !on_root, "{:?} {}", d.scope, d.value);
    }
    let measure = token("--measure");
    let measure = measure.strip_suffix("ch").expect("a measure in ch");
    assert!((60..=68).contains(&measure.parse().expect("a number")));
}

#[test]
fn corners_nest() {
    assert_eq!(token("--inset"), "var(--space-1)");
    assert_eq!(
        token("--radius-md"),
        "calc(var(--radius-sm) + var(--space-micro))"
    );
    assert_eq!(
        token("--radius-lg"),
        "calc(var(--radius-md) + var(--inset))"
    );
    for d in stylesheet().iter().filter(|d| d.name == "border-radius") {
        let shared = d.value == "inherit" || d.value.starts_with("var(--radius-");
        assert!(shared, "{:?} {}", d.scope, d.value);
    }
}

#[test]
fn motion_only_moves_transform_and_opacity() {
    assert_eq!(token("--ease"), "cubic-bezier(0.22, 1, 0.36, 1)");
    let times = ["--fast", "--base", "--slow"];
    for time in times {
        let ms = token(time);
        let ms = ms.strip_suffix("ms").expect("milliseconds");
        assert!((150..=250).contains(&ms.parse().expect("a number")));
        let still = declarations(TOKENS_CSS)
            .iter()
            .any(|d| d.inside("prefers-reduced-motion") && d.name == time && d.value == "0ms");
        assert!(still, "{time} is off for people who asked for less motion");
    }
    let timed = |words: &[&str]| matches!(words, [time, "var(--ease)"] if times.iter().any(|t| *time == format!("var({t})")));
    for d in stylesheet() {
        let words: Vec<_> = d.value.split(' ').collect();
        let fine = match d.name.as_str() {
            "transition" => d.value.split(", ").all(|one| {
                let words: Vec<_> = one.split(' ').collect();
                ["transform", "opacity"].contains(&words[0]) && timed(&words[1..])
            }),
            "animation" => words[0] == "arrive" && timed(&words[1..]),
            "animation-duration" => times.iter().any(|t| d.value == format!("var({t})")),
            "animation-timing-function" => d.value == "var(--ease)",
            name if d.inside("@keyframes") => ["transform", "opacity"].contains(&name),
            name => !name.starts_with("transition") && !name.starts_with("animation"),
        };
        assert!(fine, "{:?} {}: {}", d.scope, d.name, d.value);
    }
}
