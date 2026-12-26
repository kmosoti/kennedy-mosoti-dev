//! The stylesheet, inlined into every page so nothing waits for a second
//! request. Later layers win, whatever the specificity.

/// The only file that may name a color.
pub const TOKENS_CSS: &str = include_str!("styles/tokens.css");

pub const SITE_CSS: &str = concat!(
    "@layer tokens, base, layout, components, scenes, state;\n",
    include_str!("styles/tokens.css"),
    include_str!("styles/base.css"),
    include_str!("styles/layout.css"),
    include_str!("styles/components.css"),
    include_str!("styles/scenes.css"),
);

/// Without scripts the parts that need them go away, and what they would have
/// revealed is shown from the start.
pub const NO_SCRIPT: &str = "\
.needs-js { display: none; } \
#answer[hidden], .field[hidden] { display: grid; } \
.field + .field { margin-top: var(--space-6); } \
noscript .skills { margin-top: var(--space-4); }";

/// A color that is the same in both themes, for the few places outside the
/// stylesheet that need one.
pub fn plain_color(name: &str) -> &'static str {
    TOKENS_CSS
        .lines()
        .find_map(|line| line.trim().strip_prefix(name)?.strip_prefix(": "))
        .and_then(|value| value.strip_suffix(';'))
        .filter(|value| value.starts_with("oklch("))
        .unwrap_or("currentColor")
}
