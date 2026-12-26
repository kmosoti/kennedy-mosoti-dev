mod home;
mod projects;
mod stories;

use crate::{Theme, art};
use leptos::prelude::*;
use sim_kernel::{Piece, SiteView, mentions};

#[component]
pub fn SiteApp(site: SiteView, theme: Theme) -> impl IntoView {
    let is_k = site == SiteView::Kennedy;
    view! {
        <SiteNav on_projects=!is_k theme />
        {if is_k {
            view! { <home::KennedyView /> }.into_any()
        } else {
            view! { <projects::MoiricView /> }.into_any()
        }}
        <SiteFooter />
        <ProjectCard />
    }
}

/// Text in which every project name opens a card. Without WASM the names are
/// ordinary links.
#[component]
fn Prose(text: &'static str) -> impl IntoView {
    mentions(text)
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(s) => s.into_any(),
            Piece::Project(r) => view! {
                <a class="pj" href=format!("/moiric#{}", r.slug()) data-card=r.slug()>{r.name()}</a>
            }
            .into_any(),
        })
        .collect_view()
}

#[component]
fn ProjectCard() -> impl IntoView {
    view! {
        <div class="panel" id="card" role="dialog" hidden>
            <div class="pad">
                <h3 id="card-name"></h3>
                <p id="card-tag"></p>
                <p id="card-story"></p>
            </div>
            <div class="bar">
                <a class="btn" id="card-source" href="https://github.com/MoiricDev">"Source code"</a>
                <a class="btn alt" id="card-play" href="/moiric">"Play with it"</a>
            </div>
        </div>
    }
}

#[component]
pub fn NotFound(theme: Theme) -> impl IntoView {
    view! {
        <SiteNav on_projects=false theme />
        <main id="main">
            <header class="lost">
                <div class="wrap cols intro">
                    <h1>"This page has drifted off"</h1>
                    <div>
                        <p class="lead">"It says it's fine. It may even be having a lovely time. Either way, it isn't here. "<a href="/">"Back to the planet"</a></p>
                        <div inner_html=art::drifting_server()></div>
                    </div>
                </div>
            </header>
        </main>
    }
}

#[component]
fn SiteNav(on_projects: bool, theme: Theme) -> impl IntoView {
    let light = if theme == Theme::Light {
        "true"
    } else {
        "false"
    };
    view! {
        <a class="btn skip" href="#main">"Skip to content"</a>
        <header class="top">
            <nav class="nav wrap" aria-label="Main">
                <a class="home" href="/">"Kennedy Mosoti"</a>
                <ul class="menu">
                    <li><a href="/#work">"Work"</a></li>
                    <li><a href="/#experience">"Experience"</a></li>
                    <li><a href="/moiric" aria-current=on_projects.then_some("page")>"Side projects"</a></li>
                    <li><a href="mailto:kennedy.rmosoti@gmail.com">"Contact"</a></li>
                </ul>
                <button type="button" class="needs-js" id="btn-theme" aria-pressed=light>"Light mode"</button>
            </nav>
        </header>
    }
}

#[component]
fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="section foot" id="contact">
            <div class="wrap cols">
                <h2>"You have reached the edge of the site. Everything is fine."</h2>
                <div class="farewell">
                    <div>
                        <p>"Find me on LinkedIn as "<a href="https://www.linkedin.com/in/kennedymosoti">"kennedymosoti"</a>", or write to me."</p>
                        <a class="mail" href="mailto:kennedy.rmosoti@gmail.com">"kennedy.rmosoti"<wbr/>"@gmail.com"</a>
                        <ul class="links">
                            <li><a class="btn" href="mailto:kennedy.rmosoti@gmail.com?subject=Resume%20request">"Ask for my résumé"</a></li>
                            <li><a class="btn alt" href="https://www.linkedin.com/in/kennedymosoti">"LinkedIn"</a></li>
                            <li><a class="btn alt" href="https://github.com/kmosoti">"GitHub"</a></li>
                        </ul>
                    </div>
                    <div inner_html=art::duck()></div>
                </div>
            </div>
        </footer>
    }
}
