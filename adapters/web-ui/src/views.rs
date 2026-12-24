use crate::art;
use leptos::prelude::*;
use sim_kernel::edge::Part;
use sim_kernel::gardener::Mood;
use sim_kernel::oncall::{Move, OPENING};
use sim_kernel::{MoiricRepo, Piece, SiteView, mentions};

#[component]
pub fn SiteApp(site: SiteView) -> impl IntoView {
    let is_k = site == SiteView::Kennedy;
    view! {
        <SiteNav on_projects=!is_k />
        {if is_k {
            view! { <KennedyView /> }.into_any()
        } else {
            view! { <MoiricView /> }.into_any()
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
        <div id="card" role="dialog" hidden>
            <h3 id="card-name"></h3>
            <p id="card-tag"></p>
            <p id="card-story"></p>
            <div class="btns">
                <a class="btn" id="card-source" href="https://github.com/MoiricDev">"Source code"</a>
                <a class="btn alt" id="card-play" href="/moiric">"Play with it"</a>
            </div>
        </div>
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <SiteNav on_projects=false />
        <main>
            <header class="mhead lost">
                <div class="wrap">
                    <h1>"This page has drifted off"</h1>
                    <p class="lead">"It says it's fine. It may even be having a lovely time. Either way, it isn't here. "<a href="/">"Back to the planet"</a></p>
                    <div inner_html=art::drifting_server()></div>
                </div>
            </header>
        </main>
    }
}

#[component]
fn SiteNav(on_projects: bool) -> impl IntoView {
    view! {
        <header class="top">
            <nav class="nav wrap" aria-label="Main">
                <a class="home" href="/">"Kennedy Mosoti"</a>
                <a href="/#work">"Work"</a>
                <a href="/#experience">"Experience"</a>
                <a href="/moiric" aria-current=on_projects.then_some("page")>"Side projects"</a>
                <a href="mailto:kennedy.rmosoti@gmail.com">"Contact"</a>
                <button type="button" class="needs-js" id="btn-theme">"Dark mode"</button>
            </nav>
        </header>
    }
}

#[component]
fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="foot" id="contact">
            <div class="wrap">
                <div>
                <h2>"You have reached the edge of the site. Everything is fine."</h2>
                <p>"Find me on LinkedIn as "<a href="https://www.linkedin.com/in/kennedymosoti">"kennedymosoti"</a>", or write to me."</p>
                <a class="mail" href="mailto:kennedy.rmosoti@gmail.com">"kennedy.rmosoti@gmail.com"</a>
                <ul class="links">
                    <li><a href="mailto:kennedy.rmosoti@gmail.com?subject=Resume%20request">"Ask for my résumé"</a></li>
                    <li><a href="https://www.linkedin.com/in/kennedymosoti">"LinkedIn"</a></li>
                    <li><a href="https://github.com/kmosoti">"GitHub"</a></li>
                </ul>
                </div>
                <div inner_html=art::duck()></div>
            </div>
        </footer>
    }
}

#[component]
fn KennedyView() -> impl IntoView {
    view! {
        <main>
            {view! { <Hero /> }.into_any()}
            <section class="section wrap ask" aria-labelledby="ask">
                <h2 id="ask">"Ask me anything"</h2>
                <Terminal />
            </section>
            <div id="work">
                {view! { <OnCall /> }.into_any()}
                {view! { <SafeUpdates /> }.into_any()}
                {view! { <MoreLogs /> }.into_any()}
                {view! { <SilentFailures /> }.into_any()}
            </div>
            <section class="play" id="projects">
                <div class="wrap">
                    <h2>"Six things I build for fun"</h2>
                    <Playground />
                </div>
            </section>
            {view! { <SiteMap /> }.into_any()}
            {view! { <Heading /> }.into_any()}
            {view! { <Experience /> }.into_any()}
        </main>
    }
}

#[component]
fn Hero() -> impl IntoView {
    let chip = |m: Mood| view! { <li data-mood=m.slug()>{m.label()}</li> };
    view! {
        <section class="hero">
            <div class="wrap">
                <div class="intro">
                    <h1>"Kennedy Mosoti"</h1>
                    <p class="role">"Platform & Observability Systems Engineer"</p>
                    <p class="lead">
                        "I'm a platform and observability engineer at NETbuilder in Plano, Texas. I build automation and monitoring software for large Linux environments: safe rollouts, log pipelines, and tracking down failures across systems. Outside work, I build open-source systems tools in Rust."
                    </p>
                    <ul class="links">
                        <li><a href="#contact">"Get in touch"</a></li>
                        <li><a href="https://www.linkedin.com/in/kennedymosoti">"LinkedIn"</a></li>
                        <li><a href="https://github.com/kmosoti">"GitHub"</a></li>
                    </ul>
                    <p class="say needs-js" id="say" role="status">"Spin the planet. Poke a server. Throw the duck. Click the ground to plant something."</p>
                    <button type="button" class="btn needs-js" id="btn-trouble">"Cause a problem"</button>
                </div>
                <div class="mind needs-js" id="mind">
                    <h2>"What the gardener is thinking"</h2>
                    <ol class="round">{Mood::ROUND.map(chip).collect_view()}</ol>
                    <ul class="asides">{Mood::ASIDES.map(chip).collect_view()}</ul>
                    <p id="thought"></p>
                </div>
            </div>
            <canvas class="needs-js" id="world" role="img" aria-label="A slowly turning planet of servers. A gardener in a space suit walks to any server that needs help, while a rubber duck in a helmet floats past."></canvas>
            <noscript><div class="scene" inner_html=art::planet_scene()></div></noscript>
        </section>
    }
}

#[component]
fn Terminal() -> impl IntoView {
    let questions = [
        "What do you do?",
        "Where have you worked?",
        "What are you good at?",
        "Can I see your résumé?",
        "Who is the duck?",
        "Tell me a joke",
    ];
    view! {
        <div class="term" role="region" aria-label="Ask about my work">
            <div class="term-top"><span>"kennedy@mosoti.dev:~"</span><span>"mood: optimistic"</span></div>
            <div class="term-log" id="term-log" role="log" tabindex="0" aria-label="Answers">
                <div class="tline cmd">"$ whoami"</div>
                <div class="tline">"Kennedy Mosoti. Platform and observability engineer. I build automation and monitoring software for Linux systems, and Rust tools on the side."</div>
                <div class="tline needs-js">"Welcome aboard. Pick a question or type your own. The answers are prewritten, so if one is missing, email me."</div>
            </div>
            <div class="term-chips needs-js">
                {questions.into_iter().map(|q| view! {
                    <button type="button" class="term-chip" data-cmd=q>{q}</button>
                }).collect_view()}
            </div>
            <form class="term-form needs-js" id="term-form">
                <span aria-hidden="true">"$"</span>
                <input class="term-input" id="term-input" type="text" aria-label="Your question" placeholder="Type a question" maxlength="200" autocomplete="off" autocapitalize="off" />
                <button type="submit" class="term-send">"Ask"</button>
            </form>
        </div>
    }
}

#[component]
fn SafeUpdates() -> impl IntoView {
    view! {
        <section class="story" id="safe-updates">
            <div class="wrap">
                <h2>"Updating 3,000 servers without breaking them all"</h2>
                <p>
                    "Every update carries a risk that it has a mistake in it. Send it to every server at once and that mistake lands everywhere. So I try it on a small group, check that they are healthy, and only then update the rest in waves."
                </p>
                <div class="demo needs-js" id="rollout">
                    <div class="status-row">
                        <div style="display:contents" inner_html=art::teapot()></div>
                        <p class="demo-status" id="fstat" role="status">"3,000 servers are waiting for an update."</p>
                    </div>
                    <canvas id="fleet" role="img" aria-label="A grid of 3,000 squares, one for each server, colored by its state"></canvas>
                    <div class="btns">
                        <button type="button" class="btn" id="btn-staged">"Update in stages"</button>
                        <button type="button" class="btn alt" id="btn-at-once">"Update all at once"</button>
                    </div>
                    <ul class="key">
                        <li><i></i>"waiting"</li>
                        <li><i class="mid"></i>"updating"</li>
                        <li><i class="ok"></i>"healthy"</li>
                        <li><i class="no"></i>"thinks it is a teapot"</li>
                        <li>"One square is one server. This is an illustration. No real servers became teapots."</li>
                    </ul>
                </div>
                <details>
                    <summary>"The technical version"</summary>
                    <p>
                        "I split a monolithic SaltStack forwarder configuration into composable pieces and rolled it out across 3,000+ RHEL hosts, canary group first. The work included least-privilege systemd units, SELinux file labeling with fcontext and restorecon, and DNF patch checks on the canaries."
                    </p>
                </details>
            </div>
        </section>
    }
}

#[component]
fn OnCall() -> impl IntoView {
    let button = |m: Move| {
        view! {
            <button type="button" class=if m == Move::ReadMessages { "btn fix" } else { "btn alt" } data-move=m.slug() hidden=m == Move::ReadMessages>
                {m.label()}
            </button>
        }
    };
    view! {
        <section class="story night" id="frozen-rebuilds">
            <div class="wrap">
                <div class="late">
                    <h2>"It's the middle of the night, and you're on call"</h2>
                    <div class="needs-js" id="clock" role="img" aria-label="A clock showing the time in the story">"3:02"</div>
                </div>
                <div class="needs-js">
                    <canvas id="tube" role="img" aria-label="A job on the left, a tube carrying its messages, and a supervisor on the right"></canvas>
                    <p id="news" role="status">{OPENING}</p>
                    <div class="moves" id="moves">
                        <div><h3>"Look around"</h3><div class="btns">{Move::CLUES.map(button).collect_view()}</div></div>
                        <div><h3>"Do something"</h3><div class="btns">{Move::ACTIONS.map(button).collect_view()}</div></div>
                    </div>
                    <div class="btns after">
                        <button type="button" class="btn alt" id="btn-answer">"Skip to the answer"</button>
                        <button type="button" class="btn alt" id="btn-replay" hidden>"Play again"</button>
                    </div>
                </div>
                <div id="answer" tabindex="-1">
                    <h3>"I solved this one for real"</h3>
                    <p>
                        "Server rebuilds were freezing for more than 90 minutes. One program was sending messages, and the program in charge never read them. Once the tube was full, each waited for the other, forever."
                    </p>
                    <p>
                        "I made it read as it went, and retry more carefully. Failures fell from 18 in 63 to 4 in 67, over comparable 30-day periods."
                    </p>
                    <div class="tallies">
                        <Tally label="Before: 18 of 63 failed" failed=18 total=63 />
                        <Tally label="After: 4 of 67 failed" failed=4 total=67 />
                    </div>
                    <details>
                        <summary>"The technical version"</summary>
                        <p>
                            "A Python supervisor never drained its child process's output, so the OS pipe buffer filled, the child blocked in write(), and the supervisor waited on a process that could not exit. I added active draining, bounded I/O, explicit terminal states and safer retries. The stalls stopped, and failed transactions fell from 18/63 to 4/67 across comparable 30-day windows."
                        </p>
                    </details>
                </div>
            </div>
        </section>
    }
}

#[component]
fn Tally(label: &'static str, failed: usize, total: usize) -> impl IntoView {
    view! {
        <div>
            <h3>{label}</h3>
            <div class="tally" aria-hidden="true">
                {(0..total).map(|i| view! { <i class=if i < failed { "no" } else { "ok" }></i> }).collect_view()}
            </div>
        </div>
    }
}

#[component]
fn MoreLogs() -> impl IntoView {
    view! {
        <section class="story" id="more-logs">
            <div class="wrap split">
                <div>
                    <h2>"Making room for more records"</h2>
                    <p>
                        "Servers keep a running diary of what they do. When something breaks, that diary is how you find out why. The system that stores and searches it was outgrowing the machines it ran on, so I added more."
                    </p>
                    <p>
                        "People read those records through dashboards. I also built a set of automatic checks, so a broken dashboard is caught before anyone relies on it."
                    </p>
                    <details>
                        <summary>"The technical version"</summary>
                        <p>
                            "I expanded a distributed Splunk Enterprise deployment by 14 indexers and 2 search heads through configuration automation, scripted deterministic search-filter updates across 3,000+ Splunk roles in Python, and built a dashboard publishing pipeline that enforces 23 JSON validation rules."
                        </p>
                    </details>
                </div>
                <dl class="facts">
                    <div><dt>"14 machines added for storing records"</dt><dd><div class="units" aria-hidden="true" inner_html=art::server_row(14)></div></dd></div>
                    <div><dt>"2 machines added for searching them"</dt><dd><div class="units" aria-hidden="true" inner_html=art::server_row(2)></div></dd></div>
                    <div><dt>"23 checks before a dashboard goes live"</dt><dd><div class="units" aria-hidden="true">{(0..23).map(|_| view! { <i></i> }).collect_view()}</div></dd></div>
                </dl>
            </div>
        </section>
    }
}

#[component]
fn SilentFailures() -> impl IntoView {
    view! {
        <section class="story" id="silent-failures">
            <div class="wrap split">
                <div>
                <h2>"Catching the failures nobody notices"</h2>
                <p>
                    "Some problems make no noise. A setting changes, a server quietly drops out of monitoring, a security certificate runs out, and nobody knows until it matters. I went through 25,234 automation events to find where things no longer matched what they should be, then set up regular checks that look for it."
                </p>
                <details>
                    <summary>"The technical version"</summary>
                    <p>
                        "I reconciled Logstash configurations against source truth using 25,234 Logstash and Kafka automation telemetry events, then scheduled recurring reports on host inventory, watcher state and certificate expiry."
                    </p>
                </details>
                </div>
                <div inner_html=art::drifting_server()></div>
            </div>
        </section>
    }
}

#[component]
fn Job(
    when: &'static str,
    title: &'static str,
    #[prop(default = "")] body: &'static str,
) -> impl IntoView {
    view! {
        <div class="job">
            <div class="when">{when}</div>
            <div>
                <h3>{title}</h3>
                {(!body.is_empty()).then(|| view! { <p>{body}</p> })}
            </div>
        </div>
    }
}

#[component]
fn Experience() -> impl IntoView {
    view! {
        <section class="section wrap" id="experience">
            <h2>"Experience"</h2>
            <div class="jobs">
                <Job when="Aug 2024 to now" title="Engineer, Observability & Infrastructure, NETbuilder" body="The work stories above. I also lead investigations when incidents cross several systems, and take on-call escalations. I joined as an Associate Observability Engineer." />
                <Job when="Jan 2024 to now" title="AI Code Evaluation Contractor, DataAnnotation" body="Occasional remote work. I review Python, JavaScript and SQL written by AI for mistakes, edge cases and clarity." />
                <Job when="Jan to Nov 2023" title="Associate Solutions Architect, Amazon Web Services" body="Supported architecture reviews covering availability, security, scale and performance, and built cost tools for companies moving to the cloud. Based in Austin." />
                <Job when="Dec 2022" title="B.S. in Software Engineering, University of Texas at Arlington" />
                <Job when="May to Aug 2022" title="Software Engineering Intern, NCR Voyix" body="Built Python automation for testing mobile apps and checking releases." />
                <Job when="Jul 2019 to May 2022" title="IT Help Desk Support, ServiceLink" body="Troubleshot enterprise application and account problems, using SQL queries and reports to track them down." />
            </div>
        </section>
        <section class="section wrap" id="skills">
            <h2>"Skills and certifications"</h2>
            <dl class="skills">
                <dt>"Languages"</dt>
                <dd>"Python, Bash, SQL, JavaScript, and Rust in my own time"</dd>
                <dt>"Servers"</dt>
                <dd>"Red Hat Linux, SaltStack, systemd, SELinux, DNF, configuration management, REST APIs"</dd>
                <dt>"Monitoring"</dt>
                <dd>"Splunk Enterprise, SPL, Splunk HEC, Kafka, Logstash, incident analysis, and OpenTelemetry in my own time"</dd>
                <dt>"Cloud"</dt>
                <dd>"AWS, VMware vRA private cloud"</dd>
                <dt>"Certified in"</dt>
                <dd>"AWS Solutions Architect Associate, Splunk Admin, Splunk Core Power User, Splunk Core User, Cribl User"</dd>
            </dl>
        </section>
    }
}

/// The project tabs, the demo on its canvas, and the diagram underneath.
#[component]
fn Playground() -> impl IntoView {
    view! {
        <div class="needs-js">
            <div id="demo-tabs" role="group" aria-label="Projects">
                {MoiricRepo::ALL.into_iter().enumerate().map(|(i, repo)| view! {
                    <button type="button" data-repo=repo.slug() aria-pressed="false">
                        <span inner_html=art::planet(i)></span>
                        <b>{repo.name()}</b>
                        <small>{repo.layer_label()}</small>
                    </button>
                }).collect_view()}
            </div>
            <div class="about"><h3 id="demo-name"></h3><p id="demo-story"></p></div>
            <canvas id="demo" role="img" aria-label="An interactive drawing of the chosen project. The buttons below do everything the drawing does."></canvas>
            <p class="tell" id="demo-news" role="status"></p>
            <div class="btns" id="demo-actions"></div>
            <h3 class="how">"How it's put together"</h3>
            <canvas id="flow" role="img" aria-label="A diagram of the project's parts, with messages moving between them"></canvas>
            <details>
                <summary>"The technical version"</summary>
                <p id="demo-technical"></p>
                <p><span id="demo-status"></span>". "<a id="demo-source" href="https://github.com/MoiricDev">"Source code"</a></p>
            </details>
        </div>
        <noscript>
            <dl class="skills">
                {MoiricRepo::ALL.into_iter().map(|repo| view! {
                    <dt><a href=repo.repo_url()>{repo.name()}</a></dt>
                    <dd>{repo.story()}</dd>
                }).collect_view()}
            </dl>
        </noscript>
    }
}

#[component]
fn SiteMap() -> impl IntoView {
    let actions = [
        ("visit", "Visit the site"),
        ("crowd", "Send a crowd"),
        ("snoop", "Try to break in"),
        ("drift", "Mess with a setting"),
        ("bad", "Ship a bad update"),
        ("plug", "Unplug the recorder"),
    ];
    view! {
        <section class="story" id="this-site">
            <div class="wrap">
                <h2>"You're standing on my work"</h2>
                <p class="lead">
                    "This site runs on a server I set up, and some of the tools looking after it are ones I wrote. "
                    <span class="needs-js">"Press a button and see what happens inside, or click any part to ask what it does."</span>
                </p>
                <div class="needs-js">
                    <canvas id="map" role="img" aria-label="A diagram of the server behind this site. Every part is described under The technical version."></canvas>
                    <p class="tell" id="map-news" role="status">"All quiet. Give it something to do."</p>
                    <div class="btns" id="map-actions">
                        {actions.into_iter().enumerate().map(|(i, (act, label))| view! {
                            <button type="button" class=if i == 0 { "btn" } else { "btn alt" } data-act=act id=(act == "plug").then_some("btn-plug")>{label}</button>
                        }).collect_view()}
                    </div>
                    <p class="note">"This is an animation of how the server is set up, not a live feed from it."</p>
                </div>
                <details>
                    <summary>"The technical version"</summary>
                    <dl class="skills">
                        {Part::ALL.into_iter().map(|p| view! {
                            <dt>{p.label()}</dt>
                            <dd><Prose text=p.explain() /></dd>
                        }).collect_view()}
                    </dl>
                </details>
            </div>
        </section>
    }
}

#[component]
fn Heading() -> impl IntoView {
    let fields: [(&str, &[&str], &str); 4] = [
        (
            "Platform",
            &[
                "Changed settings on 3,000+ servers in careful stages",
                "Automated setup with SaltStack and Python",
            ],
            "Tools that let other engineers ship safely without having to ask me first.",
        ),
        (
            "Infrastructure",
            &[
                "AWS certified Solutions Architect Associate",
                "Built Nomos, which puts servers right when something changes",
                "Set up the server this site runs on",
            ],
            "Bigger systems, designed so that one bad night stays small.",
        ),
        (
            "Observability",
            &[
                "Added 14 storage and 2 search machines to a large Splunk system",
                "Checked 25,234 automation events for failures nobody had noticed",
            ],
            "Finding the quiet problems before a person has to.",
        ),
        (
            "AI engineering",
            &[
                "Built HexCore, which makes an AI assistant prove its fix works",
                "Built Milieu, where a person approves what an AI wants to do",
                "Review AI-written code for mistakes",
            ],
            "Running AI systems the way I run servers: watched, tested and easy to undo.",
        ),
    ];
    view! {
        <section class="map" id="heading">
            <div class="wrap">
                <h2>"Where I've been, and where I'm heading"</h2>
                <div class="needs-js" id="sky">
                    {fields.iter().enumerate().map(|(i, (name, ..))| view! {
                        <button type="button" data-planet=i aria-pressed="false">
                            <span inner_html=art::field_planet(i)></span>
                            {*name}
                        </button>
                    }).collect_view()}
                    <div id="ship" aria-hidden="true" inner_html=art::ship()></div>
                </div>
                <div id="skies" aria-live="polite">
                    {fields.into_iter().map(|(name, done, next)| view! {
                        <div class="field" data-panel=name>
                            <div>
                                <h3>{name}": already done"</h3>
                                <ul>{done.iter().map(|t| view! { <li><Prose text=t /></li> }).collect_view()}</ul>
                            </div>
                            <div>
                                <h3>"Heading for"</h3>
                                <p>{next}</p>
                            </div>
                        </div>
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
fn MoiricView() -> impl IntoView {
    view! {
        <main>
            <header class="mhead">
                <div class="wrap">
                    <h1>"Side projects"</h1>
                    <p class="lead">"Six open-source tools I build in Rust under the name MoiricDev, in a stable orbit around my day job. Pick one, then play with it."</p>
                </div>
            </header>
            <section class="play" id="projects" aria-label="Projects">
                <div class="wrap"><Playground /></div>
            </section>
        </main>
    }
}
