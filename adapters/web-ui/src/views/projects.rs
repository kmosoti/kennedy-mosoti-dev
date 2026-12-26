//! The six side projects: the tabs, the playable demo, and the diagram.

use super::*;
use sim_kernel::MoiricRepo;
use sim_kernel::hexcore::{ACTIONS, OPENING};

/// Which project the page shows until someone picks another.
const FIRST: MoiricRepo = MoiricRepo::HexCore;

#[component]
pub fn MoiricView() -> impl IntoView {
    view! {
        <main id="main">
            <header class="wrap cols intro">
                <h1>"Side projects"</h1>
                <p class="lead">"Six open-source tools I build in Rust under the name MoiricDev, in a stable orbit around my day job. Pick one, then play with it."</p>
            </header>
            <section class="wrap" id="projects" aria-label="Projects">
                {view! { <Playground on_own_page=true /> }.into_any()}
            </section>
        </main>
    }
}

/// Everything WASM will fill in for the first project is already here, so the
/// page keeps its shape when the script starts.
#[component]
pub fn Playground(on_own_page: bool) -> impl IntoView {
    // On the home page these come under the section's own h2.
    let heading = move |id: Option<&'static str>, text: &'static str| {
        if on_own_page {
            view! { <h2 id=id>{text}</h2> }.into_any()
        } else {
            view! { <h3 id=id>{text}</h3> }.into_any()
        }
    };
    view! {
        <div class="play needs-js" data-zone="">
            <div id="demo-tabs" role="group" aria-label="Projects">
                {MoiricRepo::ALL.into_iter().enumerate().map(|(i, repo)| view! {
                    <button type="button" class="pick" data-repo=repo.slug() aria-pressed=(repo == FIRST).to_string()>
                        <span inner_html=art::planet(i)></span>
                        <b>{repo.name()}</b>
                        <small class="meta">{repo.layer_label()}</small>
                    </button>
                }).collect_view()}
            </div>
            <div class="cols about">
                {heading(Some("demo-name"), FIRST.name())}
                <p class="lead" id="demo-story">{FIRST.story()}</p>
            </div>
            <div class="panel">
                <canvas class="screen" id="demo" role="img" aria-label="An interactive drawing of the chosen project. The buttons below do everything the drawing does."></canvas>
                <p class="status tell" id="demo-news" role="status">{OPENING}</p>
                <div class="bar" id="demo-actions">
                    {ACTIONS.into_iter().enumerate().map(|(i, (act, label))| view! {
                        <button type="button" class=if i == 0 { "btn" } else { "btn alt" } data-act=act>{label}</button>
                    }).collect_view()}
                </div>
            </div>
            <div class="cols how">
                <div>
                    {heading(None, "How it's put together")}
                    <details>
                        <summary>"The technical version"</summary>
                        <p id="demo-technical">{FIRST.technical()}</p>
                        <p class="meta"><span id="demo-status">{FIRST.status_label()}</span>". "<a id="demo-source" href=FIRST.repo_url()>"Source code"</a></p>
                    </details>
                </div>
                <canvas id="flow" role="img" aria-label="A diagram of the project's parts, with messages moving between them"></canvas>
            </div>
        </div>
        <noscript>
            <dl class="skills">
                {MoiricRepo::ALL.into_iter().map(|repo| view! {
                    <div><dt><a href=repo.repo_url()>{repo.name()}</a></dt><dd>{repo.story()}</dd></div>
                }).collect_view()}
            </dl>
        </noscript>
    }
}
