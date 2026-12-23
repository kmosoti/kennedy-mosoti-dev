use crate::art;
use crate::render_ir::RenderSpec;
use leptos::prelude::*;
use sim_kernel::{MoiricRepo, SimState, SiteView, specs};

#[component]
pub fn SiteApp(site: SiteView) -> impl IntoView {
    let st = SimState::default();
    let is_k = site == SiteView::Kennedy;
    view! {
        <SiteNav on_projects=!is_k />
        {if is_k {
            view! { <KennedyView st=st /> }.into_any()
        } else {
            view! { <MoiricView st=st /> }.into_any()
        }}
        <SiteFooter />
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
fn KennedyView(st: SimState) -> impl IntoView {
    view! {
        <main>
            <section class="hero">
                <div class="wrap">
                    <div>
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
                    </div>
                    {view! { <Terminal /> }.into_any()}
                </div>
                <div class="scene" inner_html=art::planet_scene()></div>
            </section>
            <div id="work">
                {view! { <SafeUpdates /> }.into_any()}
                {view! { <FrozenRebuilds st=st /> }.into_any()}
                {view! { <MoreLogs /> }.into_any()}
                {view! { <SilentFailures /> }.into_any()}
            </div>
            {view! { <Experience /> }.into_any()}
            {view! { <Projects /> }.into_any()}
        </main>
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
fn FrozenRebuilds(st: SimState) -> impl IntoView {
    view! {
        <section class="story" id="frozen-rebuilds">
            <div class="wrap">
                <div class="split">
                    <div>
                        <h2>"Why rebuilds froze for 90 minutes"</h2>
                        <p>
                            "Rebuilding a server is a job run by two programs. One does the work and sends messages about its progress. The other is meant to read them."
                        </p>
                        <p>
                            "It wasn't reading them. Messages piled up like letters behind a door until no more would fit, and then both programs sat waiting for each other. I found the cause and made the second program read as it goes."
                        </p>
                    </div>
                    <div class="demo">
                        <div id="mount-pipe"><RenderSpec spec=specs::pipe_spec(&st) /></div>
                        <div class="btns needs-js" style="margin-top:14px">
                            <button type="button" class="btn" id="btn-drain">"Start reading the messages"</button>
                        </div>
                    </div>
                </div>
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
                <Job when="Aug 2024 to now" title="Engineer, Observability & Infrastructure, NETbuilder" body="Everything above. I also lead investigations when incidents cross several systems, and take on-call escalations. I joined as an Associate Observability Engineer." />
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

#[component]
fn Projects() -> impl IntoView {
    view! {
        <section class="section wrap" id="projects">
            <h2>"What I build outside work"</h2>
            <div class="projects">
                {MoiricRepo::ALL.into_iter().map(|repo| view! {
                    <div>
                        <h3>{repo.name()}</h3>
                        <p>{repo.plain_summary()}</p>
                        <ul class="links">
                            <li><a href=format!("/moiric#{}", repo.slug()) aria-label=format!("Try {}", repo.name())>"Try it"</a></li>
                            <li><a href=repo.repo_url() aria-label=format!("{} source code", repo.name())>"Source code"</a></li>
                        </ul>
                    </div>
                }).collect_view()}
            </div>
        </section>
    }
}

#[component]
fn MoiricView(st: SimState) -> impl IntoView {
    let first = MoiricRepo::HexCore;
    view! {
        <main>
            <header class="mhead">
                <div class="wrap">
                    <h1>"Side projects"</h1>
                    <p class="lead">"Six open-source tools I build in Rust under the name MoiricDev, in a stable orbit around my day job. Pick one to see what it does, then press the buttons to try the idea."</p>
                </div>
            </header>
            <div class="mgrid wrap">
                <div class="rail" role="group" aria-label="Projects" id="mrail">
                    {MoiricRepo::ALL.into_iter().enumerate().map(|(i, repo)| view! {
                        <button type="button" class="rb" data-m=repo.slug() aria-pressed=if repo == first { "true" } else { "false" }>
                            <span style="display:contents" inner_html=art::planet(i)></span>
                            <span>{repo.name()}</span>
                            <small>{repo.layer_label()}</small>
                        </button>
                    }).collect_view()}
                </div>
                <section class="stage" aria-label="Selected project">
                    <h2 id="mt">{first.name()}</h2>
                    <p id="mplain">{first.plain_summary()}</p>
                    <p class="mstatus"><span id="mstat">{first.status_label()}</span>". "<a id="mu" href=first.repo_url()>"Source code"</a></p>
                    <div id="mount-moiric"><RenderSpec spec=specs::repo_spec(&st) width=640.0 /></div>
                    <div class="btns" id="ctl"></div>
                    <div class="log needs-js">
                        <h3>"What just happened"</h3>
                        <div id="led" role="log" tabindex="0" aria-label="What just happened"></div>
                    </div>
                    <details>
                        <summary>"The technical version"</summary>
                        <p id="md"></p>
                        <p id="mi"></p>
                        <p><button type="button" class="btn alt needs-js" id="btn-inspect-ir">"Show the data behind this diagram"</button></p>
                    </details>
                </section>
            </div>
        </main>
        <dialog id="ir-dialog" aria-labelledby="ir-dlg-title">
            <div class="dlg-head">
                <strong id="ir-dlg-title">"Diagram data"</strong>
                <button type="button" class="btn" id="ir-dlg-close">"Close"</button>
            </div>
            <pre class="dlg-pre" id="ir-dlg-json"></pre>
        </dialog>
    }
}
