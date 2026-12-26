#![forbid(unsafe_code)]

pub mod art;
pub mod css;
pub mod views;

use leptos::prelude::*;
use sim_kernel::SiteView;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticPaths {
    pub init_js: String,
    pub font_woff2: String,
    pub font_sans_woff2: String,
}

impl Default for StaticPaths {
    fn default() -> Self {
        Self {
            init_js: String::from("/pkg/init.js"),
            font_woff2: String::from("/fonts/inconsolata.woff2"),
            font_sans_woff2: String::from("/fonts/schibsted-grotesk.woff2"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

pub fn render_page(site: SiteView) -> String {
    render_page_with_paths(site, &StaticPaths::default(), Theme::default())
}

pub fn render_page_with_paths(site: SiteView, paths: &StaticPaths, theme: Theme) -> String {
    let title = match site {
        SiteView::Kennedy => "Kennedy Mosoti, Platform &amp; Observability Engineer",
        SiteView::Moiric => "Side projects by Kennedy Mosoti",
    };
    let description = match site {
        SiteView::Kennedy => {
            "I'm a platform and observability engineer at NETbuilder in Plano, Texas. I build automation and monitoring software for large Linux environments: safe rollouts, log pipelines, and tracking down failures across systems. Outside work, I build open-source systems tools in Rust."
        }
        SiteView::Moiric => {
            "Six open-source tools built in Rust, each with a small demo you can play with."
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
    let body_html = view! { <views::SiteApp site=site theme=theme /> }.to_html();
    let page = Page {
        title,
        description,
        url,
        site_attr,
        body_html: &body_html,
    };
    document(&page, paths, theme)
}

pub fn render_not_found(paths: &StaticPaths, theme: Theme) -> String {
    let body_html = view! { <views::NotFound theme=theme /> }.to_html();
    let page = Page {
        title: "Lost in space",
        description: "This page has drifted off.",
        url: "https://kennedy.mosoti.dev/",
        site_attr: "kennedy",
        body_html: &body_html,
    };
    document(&page, paths, theme)
}

struct Page<'a> {
    title: &'a str,
    description: &'a str,
    url: &'a str,
    site_attr: &'a str,
    body_html: &'a str,
}

fn document(page: &Page<'_>, paths: &StaticPaths, theme: Theme) -> String {
    let Page {
        title,
        description,
        url,
        site_attr,
        body_html,
    } = page;
    let (font_sans, font_mono) = (&paths.font_sans_woff2, &paths.font_woff2);
    let style = css::SITE_CSS
        .replace("/fonts/inconsolata.woff2", font_mono)
        .replace("/fonts/schibsted-grotesk.woff2", font_sans);
    let init_js = &paths.init_js;
    let no_script = css::NO_SCRIPT;
    let theme = theme.name();
    let (tile, letter) = (
        css::plain_color("--accent"),
        css::plain_color("--on-accent"),
    );
    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="{theme}">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect width='16' height='16' fill='{tile}'/%3E%3Cpath d='M4 3h2.4v4.2L9.6 3h2.9L8.9 7.6l3.8 5.4H9.8L7.2 9.3l-.8 1V13H4z' fill='{letter}'/%3E%3C/svg%3E">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{url}">
<meta property="og:type" content="website">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{url}">
<meta name="twitter:card" content="summary">
<link rel="preload" href="{font_sans}" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="{font_mono}" as="font" type="font/woff2" crossorigin>
<style>{style}</style>
<noscript><style>{no_script}</style></noscript>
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
