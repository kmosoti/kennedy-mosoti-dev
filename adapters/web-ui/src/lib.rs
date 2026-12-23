#![forbid(unsafe_code)]

pub mod css;
pub mod render_ir;
pub mod views;

use leptos::prelude::*;
use sim_kernel::SiteView;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticPaths {
    pub init_js: String,
    pub font_woff2: String,
}

impl Default for StaticPaths {
    fn default() -> Self {
        Self {
            init_js: String::from("/pkg/init.js"),
            font_woff2: String::from("/fonts/inconsolata.woff2"),
        }
    }
}

pub fn render_page(site: SiteView) -> String {
    render_page_with_paths(site, &StaticPaths::default())
}

pub fn render_page_with_paths(site: SiteView, paths: &StaticPaths) -> String {
    let title = match site {
        SiteView::Kennedy => "kennedy.mosoti.dev | Platform & Observability Systems Engineer",
        SiteView::Moiric => "moiric.mosoti.dev | Independent Rust Systems",
    };
    let site_attr = match site {
        SiteView::Kennedy => "kennedy",
        SiteView::Moiric => "moiric",
    };
    let body_html = view! { <views::SiteApp site=site /> }.to_html();
    let style = css::SITE_CSS.replace("/fonts/inconsolata.woff2", &paths.font_woff2);
    let init_js = &paths.init_js;
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="light dark">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect width='16' height='16' rx='3' fill='%2307080a'/%3E%3Ccircle cx='8' cy='8' r='4' fill='%235eead4'/%3E%3C/svg%3E">
<title>{title}</title>
<style>{style}</style>
<script type="module" src="{init_js}"></script>
</head>
<body>
<div id="shell" data-theme="dark" data-site="{site_attr}">
<div class="grid-bg" aria-hidden="true"></div>
<div class="scan" aria-hidden="true"></div>
{body_html}
</div>
</body>
</html>"#
    )
}
