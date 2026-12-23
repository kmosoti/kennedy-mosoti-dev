#![forbid(unsafe_code)]

pub mod art;
pub mod css;
pub mod render_ir;
pub mod views;

use leptos::prelude::*;
use sim_kernel::SiteView;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticPaths {
    pub init_js: String,
    pub font_woff2: String,
    pub font_sans_woff2: String,
    pub font_display_woff2: String,
}

impl Default for StaticPaths {
    fn default() -> Self {
        Self {
            init_js: String::from("/pkg/init.js"),
            font_woff2: String::from("/fonts/inconsolata.woff2"),
            font_sans_woff2: String::from("/fonts/schibsted-grotesk.woff2"),
            font_display_woff2: String::from("/fonts/unbounded.woff2"),
        }
    }
}

pub fn render_page(site: SiteView) -> String {
    render_page_with_paths(site, &StaticPaths::default())
}

pub fn render_page_with_paths(site: SiteView, paths: &StaticPaths) -> String {
    let title = match site {
        SiteView::Kennedy => "Kennedy Mosoti, Platform &amp; Observability Engineer",
        SiteView::Moiric => "Side projects by Kennedy Mosoti",
    };
    let description = match site {
        SiteView::Kennedy => {
            "I'm a platform and observability engineer at NETbuilder in Plano, Texas. I build automation and monitoring software for large Linux environments: safe rollouts, log pipelines, and tracking down failures across systems. Outside work, I build open-source systems tools in Rust."
        }
        SiteView::Moiric => {
            "Six open-source tools built in Rust, each with a small demo you can try."
        }
    };
    let url = match site {
        SiteView::Kennedy => "https://kennedy.mosoti.dev/",
        SiteView::Moiric => "https://kennedy.mosoti.dev/moiric",
    };
    let site_attr = match site {
        SiteView::Kennedy => "kennedy",
        SiteView::Moiric => "moiric",
    };
    let body_html = view! { <views::SiteApp site=site /> }.to_html();
    document(title, description, url, site_attr, &body_html, paths)
}

pub fn render_not_found(paths: &StaticPaths) -> String {
    let body_html = view! { <views::NotFound /> }.to_html();
    document(
        "Lost in space",
        "This page has drifted off.",
        "https://kennedy.mosoti.dev/",
        "kennedy",
        &body_html,
        paths,
    )
}

fn document(
    title: &str,
    description: &str,
    url: &str,
    site_attr: &str,
    body_html: &str,
    paths: &StaticPaths,
) -> String {
    let style = css::SITE_CSS
        .replace("/fonts/inconsolata.woff2", &paths.font_woff2)
        .replace("/fonts/schibsted-grotesk.woff2", &paths.font_sans_woff2);
    let style = style.replace("/fonts/unbounded.woff2", &paths.font_display_woff2);
    let font_display = &paths.font_display_woff2;
    let font_sans = &paths.font_sans_woff2;
    let init_js = &paths.init_js;
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="light dark">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect width='16' height='16' fill='%23ffd21f'/%3E%3Cpath d='M4 3h2.4v4.2L9.6 3h2.9L8.9 7.6l3.8 5.4H9.8L7.2 9.3l-.8 1V13H4z' fill='%2317181a'/%3E%3C/svg%3E">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{url}">
<meta property="og:type" content="website">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{url}">
<meta name="twitter:card" content="summary">
<link rel="preload" href="{font_sans}" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="{font_display}" as="font" type="font/woff2" crossorigin>
<style>{style}</style>
<noscript><style>.needs-js {{ display: none !important; }}</style></noscript>
<script type="module" src="{init_js}"></script>
</head>
<body>
<div id="shell" data-site="{site_attr}">
{body_html}
</div>
</body>
</html>"#
    )
}
