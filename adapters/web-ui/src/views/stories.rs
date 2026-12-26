//! The work stories, and the story of the server behind the site.

use super::*;
use sim_kernel::edge::Part;
use sim_kernel::oncall::{Move, OPENING};

#[component]
pub fn OnCall() -> impl IntoView {
    let button = |m: Move| {
        view! {
            <button type="button" class=if m == Move::ReadMessages { "btn" } else { "btn alt" } data-move=m.slug() hidden=m == Move::ReadMessages>
                {m.label()}
            </button>
        }
    };
    view! {
        <section class="section" id="frozen-rebuilds">
            <div class="wrap cols">
                <h2>"It's the middle of the night, and you're on call"</h2>
                <div class="needs-js" id="clock">"3:02"</div>
                <div class="panel full needs-js" data-zone="">
                    <canvas class="screen" id="tube" role="img" aria-label="A job on the left, a tube carrying its messages, and a supervisor on the right"></canvas>
                    <div class="case">
                        <p id="news" role="status">{OPENING}</p>
                        <div id="moves">
                            <div><h3>"Look around"</h3><div class="btns">{Move::CLUES.map(button).collect_view()}</div></div>
                            <div><h3>"Do something"</h3><div class="btns">{Move::ACTIONS.map(button).collect_view()}</div></div>
                        </div>
                    </div>
                    <div class="bar">
                        <button type="button" class="btn alt" id="btn-answer">"Skip to the answer"</button>
                        <button type="button" class="btn alt" id="btn-replay" hidden>"Play again"</button>
                    </div>
                </div>
                <div class="cols full" id="answer" tabindex="-1" hidden>
                    <h3>"I solved this one for real"</h3>
                    <div class="stack">
                        <p>
                            "Server rebuilds were freezing for more than 90 minutes. One program was sending messages, and the program in charge never read them. Once the tube was full, each waited for the other, forever."
                        </p>
                        <p>
                            "I made it read as it went, and retry more carefully. Failures fell from 18 in 63 to 4 in 67, over comparable 30-day periods."
                        </p>
                        <div class="tallies">
                            <Tally when="Before: " failed=18 total=63 />
                            <Tally when="After: " failed=4 total=67 />
                        </div>
                        <Technical>
                            <p>
                                "A Python supervisor never drained its child process's output, so the OS pipe buffer filled, the child blocked in write(), and the supervisor waited on a process that could not exit. I added active draining, bounded I/O, explicit terminal states and safer retries. The stalls stopped, and failed transactions fell from 18/63 to 4/67 across comparable 30-day windows."
                            </p>
                        </Technical>
                    </div>
                </div>
            </div>
        </section>
    }
}

/// The engineering detail behind a story, folded away until it is asked for.
#[component]
fn Technical(children: Children) -> impl IntoView {
    view! {
        <details>
            <summary>"The technical version"</summary>
            {children()}
        </details>
    }
}

#[component]
fn Tally(when: &'static str, failed: usize, total: usize) -> impl IntoView {
    view! {
        <div>
            <h3>{when}<span class="num">{failed}</span>" of "<span class="num">{total}</span>" failed"</h3>
            <div class="tally" aria-hidden="true">
                {(0..total).map(|i| view! { <i class=(i < failed).then_some("no")></i> }).collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn SafeUpdates() -> impl IntoView {
    view! {
        <section class="section" id="safe-updates">
            <div class="wrap cols">
                <div class="stack">
                    <h2>"Updating 3,000 servers without breaking them all"</h2>
                    <p>
                        "Every update carries a risk that it has a mistake in it. Send it to every server at once and that mistake lands everywhere. So I try it on a small group, check that they are healthy, and only then update the rest in waves."
                    </p>
                    <Technical>
                        <p>
                            "I split a monolithic SaltStack forwarder configuration into composable pieces and rolled it out across 3,000+ RHEL hosts, canary group first. The work included least-privilege systemd units, SELinux file labeling with fcontext and restorecon, and DNF patch checks on the canaries."
                        </p>
                    </Technical>
                </div>
                <div class="panel needs-js" id="rollout" data-zone="">
                    <div class="screen squares">
                        <canvas id="fleet" role="img" aria-label="A grid of 3,000 squares, one for each server, colored by its state"></canvas>
                    </div>
                    <div class="pad">
                        <ul class="key meta">
                            <li><i></i>"waiting"</li>
                            <li><i class="mid"></i>"updating"</li>
                            <li><i class="ok"></i>"healthy"</li>
                            <li><i class="no"></i>"thinks it is a teapot"</li>
                            <li>"One square is one server. This is an illustration. No real servers became teapots."</li>
                        </ul>
                        <div class="status-row">
                            <p class="status" id="fstat" role="status">"3,000 servers are waiting for an update."</p>
                            <div inner_html=art::teapot()></div>
                        </div>
                    </div>
                    <div class="bar">
                        <button type="button" class="btn" id="btn-staged">"Update in stages"</button>
                        <button type="button" class="btn alt" id="btn-at-once">"Update all at once"</button>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
pub fn MoreLogs() -> impl IntoView {
    let row = |count: &'static str, what: &'static str, picture: AnyView| {
        view! {
            <div>
                <dt><b class="num">{count}</b>{what}</dt>
                <dd class="units" aria-hidden="true">{picture}</dd>
            </div>
        }
    };
    let servers =
        |n: usize| view! { <div class="units" inner_html=art::server_row(n)></div> }.into_any();
    let checks = (0..23).map(|_| view! { <i></i> }).collect_view().into_any();
    view! {
        <section class="section" id="more-logs">
            <div class="wrap cols">
                <div class="stack">
                    <h2>"Making room for more records"</h2>
                    <p>
                        "Servers keep a running diary of what they do. When something breaks, that diary is how you find out why. The system that stores and searches it was outgrowing the machines it ran on, so I added more."
                    </p>
                    <p>
                        "People read those records through dashboards. I also built a set of automatic checks, so a broken dashboard is caught before anyone relies on it."
                    </p>
                    <Technical>
                        <p>
                            "I expanded a distributed Splunk Enterprise deployment by 14 indexers and 2 search heads through configuration automation, scripted deterministic search-filter updates across 3,000+ Splunk roles in Python, and built a dashboard publishing pipeline that enforces 23 JSON validation rules."
                        </p>
                    </Technical>
                </div>
                <dl class="facts">
                    {row("14", " machines added for storing records", servers(14))}
                    {row("2", " machines added for searching them", servers(2))}
                    {row("23", " checks before a dashboard goes live", checks)}
                </dl>
            </div>
        </section>
    }
}

#[component]
pub fn SilentFailures() -> impl IntoView {
    view! {
        <section class="section" id="silent-failures">
            <div class="wrap cols">
                <div class="stack">
                    <h2>"Catching the failures nobody notices"</h2>
                    <p>
                        "Some problems make no noise. A setting changes, a server quietly drops out of monitoring, a security certificate runs out, and nobody knows until it matters. I went through 25,234 automation events to find where things no longer matched what they should be, then set up regular checks that look for it."
                    </p>
                    <Technical>
                        <p>
                            "I reconciled Logstash configurations against source truth using 25,234 Logstash and Kafka automation telemetry events, then scheduled recurring reports on host inventory, watcher state and certificate expiry."
                        </p>
                    </Technical>
                </div>
                <div inner_html=art::drifting_server()></div>
            </div>
        </section>
    }
}

#[component]
pub fn SiteMap() -> impl IntoView {
    let actions = [
        ("visit", "Visit the site"),
        ("crowd", "Send a crowd"),
        ("snoop", "Try to break in"),
        ("drift", "Mess with a setting"),
        ("bad", "Ship a bad update"),
        ("plug", "Unplug the recorder"),
    ];
    view! {
        <section class="section" id="this-site">
            <div class="wrap cols">
                <h2>"You're standing on my work"</h2>
                <p class="lead">
                    "This site runs on a server I set up, and some of the tools looking after it are ones I wrote. "
                    <span class="needs-js">"Press a button and see what happens inside, or click any part to ask what it does."</span>
                </p>
                <div class="panel full needs-js" data-zone="">
                    <canvas class="screen" id="map" role="img" aria-label="A diagram of the server behind this site. Every part is described under The technical version."></canvas>
                    <p class="status tell" id="map-news" role="status">"All quiet. Give it something to do."</p>
                    <div class="bar" id="map-actions">
                        {actions.into_iter().enumerate().map(|(i, (act, label))| view! {
                            <button type="button" class=if i == 0 { "btn" } else { "btn alt" } data-act=act id=(act == "plug").then_some("btn-plug")>{label}</button>
                        }).collect_view()}
                    </div>
                </div>
                <p class="meta needs-js">"This is an animation of how the server is set up, not a live feed from it."</p>
                <Technical>
                    <dl class="skills">
                        {Part::ALL.into_iter().map(|p| view! {
                            <div><dt>{p.label()}</dt><dd><Prose text=p.explain() /></dd></div>
                        }).collect_view()}
                    </dl>
                </Technical>
            </div>
        </section>
    }
}
