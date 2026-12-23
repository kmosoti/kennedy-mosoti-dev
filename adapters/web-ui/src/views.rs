use crate::render_ir::RenderSpec;
use leptos::prelude::*;
use sim_kernel::{MoiricRepo, SimState, SiteView, specs};

#[component]
pub fn SiteApp(site: SiteView) -> impl IntoView {
    let st = SimState::default();
    let is_k = site == SiteView::Kennedy;
    view! {
        <header class="navw">
            <nav class="nav" aria-label="Primary">
                <a class=if is_k { "np on" } else { "np" } href="/">"kennedy.mosoti.dev"</a>
                <a class=if !is_k { "np on" } else { "np" } href="/moiric">"moiric.mosoti.dev"</a>
                <span class="sep" aria-hidden="true"></span>
                <button type="button" class="np" id="btn-theme">"Dark"</button>
            </nav>
        </header>
        {if is_k {
            view! { <KennedyView st=st /> }.into_any()
        } else {
            view! { <MoiricView st=st /> }.into_any()
        }}
        <dialog id="ir-dialog" aria-labelledby="ir-dlg-title">
            <div class="dlg-head">
                <strong id="ir-dlg-title">"VisualSpec IR"</strong>
                <button type="button" class="ghost" id="ir-dlg-close">"close"</button>
            </div>
            <pre class="dlg-pre" id="ir-dlg-json"></pre>
        </dialog>
    }
}

#[component]
fn KennedyView(st: SimState) -> impl IntoView {
    let pipe = specs::pipe_spec(&st);
    let topo = specs::topo_spec(&st, 10_000);
    view! {
        <main class="k">
            <section class="hero">
                <div>
                    <p class="eyebrow"><span class="orb"></span>"kennedy.mosoti.dev · Richardson, TX · UTC "<span id="utc">"--:--:--"</span></p>
                    <h1>"Platform & Observability " <em>"Systems Engineer"</em></h1>
                    <p class="lead">
                        "I'm Kennedy Mosoti. I keep large fleets of Linux servers updated, healthy, and observable — automating configuration rollouts and tracking down why complex pipelines stall or lose data. Outside of work I build open-source Rust tools under MoiricDev."
                    </p>
                    <div class="glance">
                        <div class="gcard">
                            <span class="gcard-lbl">"Current role"</span>
                            <span class="gcard-val">"Engineer at NETbuilder (Plano, TX)"</span>
                        </div>
                        <div class="gcard">
                            <span class="gcard-lbl">"Day-to-day"</span>
                            <span class="gcard-val">"Linux fleets, automation & log monitoring"</span>
                        </div>
                        <div class="gcard">
                            <span class="gcard-lbl">"Side work"</span>
                            <span class="gcard-val">"6 open-source Rust systems tools"</span>
                        </div>
                    </div>
                    <div class="acts">
                        <a class="tl" href="https://github.com/kmosoti" target="_blank" rel="noopener noreferrer">"github.com/kmosoti"</a>
                        <a class="tl" href="https://github.com/MoiricDev" target="_blank" rel="noopener noreferrer">"github.com/MoiricDev"</a>
                        <a class="tl" href="https://www.linkedin.com/in/kennedymosoti" target="_blank" rel="noopener noreferrer">"linkedin.com/in/kennedymosoti"</a>
                        <a class="tl" href="mailto:kennedy.rmosoti@gmail.com">"kennedy.rmosoti@gmail.com"</a>
                        <a class="ghost" href="/moiric">"Explore side projects ->"</a>
                    </div>
                </div>

                <div class="term" id="hero-term" role="region" aria-label="Interactive terminal">
                    <div class="term-top">
                        <span>"kennedy@mosoti.dev:~"</span>
                        <span id="wasm-hud">"online"</span>
                    </div>
                    <div class="term-log" id="term-log">
                        <div class="tline cmd">"kennedy@mosoti.dev:~$ whoami"</div>
                        <div class="tline out">"Kennedy Mosoti · Platform & Observability Systems Engineer"</div>
                        <div class="tline cmd">"kennedy@mosoti.dev:~$ focus"</div>
                        <div class="tline out">"Keeping 3,000+ Linux servers patched, converged & monitored."</div>
                        <div class="tline cmd">"kennedy@mosoti.dev:~$ try"</div>
                        <div class="tline ok">"Click any quick button below, or type 'help' to ask about my work."</div>
                    </div>
                    <div class="term-chips">
                        <button type="button" class="term-chip" data-cmd="ask experience">"experience"</button>
                        <button type="button" class="term-chip" data-cmd="ask skills">"skills"</button>
                        <button type="button" class="term-chip" data-cmd="ask certifications">"certifications"</button>
                        <button type="button" class="term-chip" data-cmd="ask pipe deadlock">"pipe fix"</button>
                        <button type="button" class="term-chip" data-cmd="repos">"projects"</button>
                        <button type="button" class="term-chip" data-cmd="help">"help"</button>
                    </div>
                    <form class="term-form" id="term-form">
                        <span class="term-prompt">"$"</span>
                        <input class="term-input" id="term-input" type="text" placeholder="Ask about experience, skills, Splunk, Nomos..." autocomplete="off" />
                        <span class="term-cursor" aria-hidden="true"></span>
                    </form>
                </div>
            </section>

            <div class="fleet">
                <div class="viz-head">
                    <span class="viz-title">"Safe staged rollout across 3,000+ Linux servers"</span>
                    <div class="fs" id="fstat">"canary cohort · 0 / 3,000+ hosts"</div>
                </div>
                <div class="legend" aria-label="Rollout status legend">
                    <span><i class="lg-wait"></i>"grey = waiting"</span>
                    <span><i class="lg-canary"></i>"amber = canary test group"</span>
                    <span><i class="lg-done"></i>"teal = updated & verified"</span>
                </div>
                <canvas id="fleet" aria-label="Fleet rollout animation: canary cohort followed by staged waves"></canvas>
            </div>
            <p class="cap">
                <strong>"Why stage rollouts?"</strong>
                " Changing thousands of servers at once risks widespread outages. I split a monolithic SaltStack forwarder config into smaller pieces, tested on a small canary group first, then expanded wave by wave across 3,000+ RHEL hosts with least-privilege systemd, SELinux labeling, and DNF patch checks."
            </p>

            <section class="ins">
                <div>
                    <div class="big">"pipe I/O"</div>
                    <h2>"Fixing 90+ minute rebuild hangs"</h2>
                    <dl class="pfr">
                        <dt class="pfr-prob">"Problem"</dt>
                        <dd>"Server rebuild jobs stalled for 90+ minutes even after the remote work finished — unread output filled the OS pipe buffer and froze the process."</dd>
                        <dt>"Fix"</dt>
                        <dd>"Drained subprocess output actively, bounded I/O buffers, added clear terminal states, and tightened retry handling in Python."</dd>
                        <dt class="pfr-res">"Result"</dt>
                        <dd>"Stalls stopped completely and failed transactions dropped from 18/63 to 4/67 across comparable 30-day windows."</dd>
                    </dl>
                    <div class="tx-row">
                        <span class="tx-lbl">"Before · 18/63"</span>
                        <div class="tx">{(0..30).map(|i| view! { <i class=if i < 9 { "b" } else { "" }></i> }).collect_view()}</div>
                    </div>
                    <div class="tx-row">
                        <span class="tx-lbl">"After  ·  4/67"</span>
                        <div class="tx">{(0..30).map(|i| view! { <i class=if i < 2 { "b" } else { "" }></i> }).collect_view()}</div>
                    </div>
                </div>
                <div class="iv">
                    <div id="mount-pipe"><RenderSpec spec=pipe /></div>
                    <div style="display:flex;flex-wrap:wrap;gap:8px 12px;align-items:center;margin-top:8px">
                        <button type="button" class="ghost" id="btn-drain" aria-pressed="false">"Simulate fix: turn pipe drain on"</button>
                        <span class="cue">"Click to watch draining clear the stall"</span>
                    </div>
                </div>
            </section>

            <section class="ins rev">
                <div>
                    <div class="big">"scale-out"</div>
                    <h2>"Expanding a distributed Splunk log platform"</h2>
                    <dl class="pfr">
                        <dt class="pfr-prob">"Problem"</dt>
                        <dd>"Log volume outgrew the existing cluster, and manual dashboard/role updates risked breaking queries across 3,000+ user roles."</dd>
                        <dt>"Fix"</dt>
                        <dd>"Added 14 indexers (storage) and 2 search heads (queries) via config automation, scripted deterministic role-filter updates, and built an automated publishing pipeline."</dd>
                        <dt class="pfr-res">"Result"</dt>
                        <dd>"Cluster scaled cleanly and every dashboard passed 23 validation checks before going live."</dd>
                    </dl>
                    <div class="lb">"23 automated dashboard validation checks (all passing)"</div>
                    <div class="vt" aria-hidden="true">{(0..23).map(|i| view! { <i style=format!("--i:{i}")></i> }).collect_view()}</div>
                    <p id="tstat" style="font:12px var(--mono);color:var(--hud)">"16 indexers (+14) · 4 search heads (+2)"</p>
                </div>
                <div class="iv">
                    <div id="mount-topo"><RenderSpec spec=topo width=560.0 /></div>
                    <div style="display:flex;flex-wrap:wrap;gap:8px 12px;align-items:center;margin-top:8px">
                        <button type="button" class="ghost" id="btn-replay-topo">"replay scale-out"</button>
                        <span class="cue">"Watches +14 indexers & +2 search heads come online"</span>
                    </div>
                </div>
            </section>

            <section class="ins">
                <div>
                    <div class="big">"ingest path"</div>
                    <h2>"Catching config drift & silent failures early"</h2>
                    <dl class="pfr">
                        <dt class="pfr-prob">"Problem"</dt>
                        <dd>"Logstash/Kafka configs could silently drift from expected state, leaving hosts missing from monitoring or certificates expiring unexpectedly."</dd>
                        <dt>"Fix"</dt>
                        <dd>"Analyzed 25,234 automation telemetry events to reconcile configs against source truth and scheduled automated checks."</dd>
                        <dt class="pfr-res">"Result"</dt>
                        <dd>"Clear, recurring visibility into host inventory, watcher health, and upcoming certificate expirations."</dd>
                    </dl>
                </div>
                <div class="iv">
                    <div class="t1-wrap">
                        <div class="t1-head"><span>"reconciliation stream"</span><span id="evn">"0 / 25,234"</span></div>
                        <p class="ev-sub">"Simulation: checking 25,234 configs, watchers & certificate expiry"</p>
                        <div class="evb"><i id="evb" style="width:0%"></i></div>
                        <pre id="ev"></pre>
                    </div>
                </div>
            </section>

            <h2 class="sh">"Trajectory"</h2>
            <div class="traj" id="traj">
                <div class="tf"></div>
                <div class="td"></div>
                <div class="wp"><div class="wd">"Jul 2019 - May 2022"</div><div class="wt">"ServiceLink · IT Help Desk Support"</div><p>"Troubleshot enterprise applications and account workflows using SQL queries and operational reporting."</p></div>
                <div class="wp"><div class="wd">"May - Aug 2022"</div><div class="wt">"NCR Voyix · Software Engineering Intern"</div><p>"Built Python automation for mobile integration testing and release validation."</p></div>
                <div class="wp"><div class="wd">"Dec 2022"</div><div class="wt">"University of Texas at Arlington · B.S. in Software Engineering"</div></div>
                <div class="wp"><div class="wd">"Jan - Nov 2023"</div><div class="wt">"Amazon Web Services · Associate Solutions Architect (Austin, TX)"</div><p>"Supported enterprise architecture evaluations covering availability, security, scale, and performance; built cloud-migration TCO cost-modeling tools and an AWS Amplify/JavaScript prototype."</p></div>
                <div class="wp"><div class="wd">"Jan 2024 - Present"</div><div class="wt">"DataAnnotation.tech · AI Code Evaluation Contractor (Intermittent, Remote)"</div><p>"Evaluated AI-generated Python, JavaScript, and SQL for correctness, edge-case behavior, maintainability, efficiency, and instruction compliance."</p></div>
                <div class="wp"><div class="wd">"Aug 2024 - Present"</div><div class="wt">"NETbuilder · Engineer (Observability & Infrastructure) · Plano, TX"</div><p>"Formerly Associate Observability Engineer. Expanded Splunk Enterprise topology (+14 indexers, +2 search heads), refactored SaltStack forwarder configs across 3,000+ RHEL hosts with SELinux/systemd hardening and DNF canary validation, eliminated 90+ min Python rebuild stalls, and led multi-layer incident RCA and on-call escalation."</p></div>
            </div>

            <h2 class="sh">"Technical Skills"</h2>
            <div class="ind">
                <b>"Languages"</b>
                <span>"Python · Bash · SQL · JavaScript · Rust (independent)"</span>
                <b>"Infrastructure"</b>
                <span>"SaltStack · RHEL/Linux · systemd · SELinux · DNF · REST/HTTP APIs · Config Management · Desired-State Reconciliation"</span>
                <b>"Observability"</b>
                <span>"Splunk Enterprise · SPL · Splunk HEC · Apache Kafka · Logstash · Incident RCA · OpenTelemetry (independent)"</span>
                <b>"Cloud & IaaS"</b>
                <span>"Private Cloud IaaS (VMware vRA APIs) · AWS (architecture & certification)"</span>
            </div>

            <h2 class="sh">"Certifications"</h2>
            <div class="certs">
                <span class="ir-badge">"AWS Certified Solutions Architect – Associate"</span>
                <span class="ir-badge">"Splunk Certified Admin"</span>
                <span class="ir-badge">"Splunk Core Certified Power User"</span>
                <span class="ir-badge">"Splunk Core Certified User"</span>
                <span class="ir-badge">"Cribl Certified User"</span>
            </div>

            <h2 class="sh">"Personal Rust projects (MoiricDev)"</h2>
            <div class="ind">
                {MoiricRepo::ALL.into_iter().map(|repo| view! {
                    <b>{repo.name()}</b>
                    <div>
                        <span class="proj-desc">{repo.plain_summary()}</span>
                        <span class="proj-sub">
                            {repo.layer_label()}" · "
                            <a class="tl" href=repo.repo_url() target="_blank" rel="noopener noreferrer">"source"</a>
                            " · "
                            <a class="tl" href="/moiric">"interactive demo"</a>
                        </span>
                    </div>
                }).collect_view()}
            </div>

            <footer class="foot">
                <span>"kennedy.mosoti.dev"</span>
                <a class="tl" href="/moiric">"moiric.mosoti.dev ->"</a>
            </footer>
        </main>
    }
}

#[component]
fn MoiricView(st: SimState) -> impl IntoView {
    let initial_spec = specs::repo_spec(&st);
    view! {
        <main class="m">
            <header class="mtop">
                <div>
                    <p class="eyebrow"><span class="orb"></span>"moiric.mosoti.dev · Independent Rust projects"</p>
                    <h1>"Independent Rust projects with " <em>"explicit"</em> " state."</h1>
                    <p class="mintro">"Interactive diagrams of six open-source Rust tools I build outside of work — pick any project on the left to see what problem it solves and try its controls."</p>
                </div>
                <div class="inv">
                    <span><i class="led"></i>"Rust"</span>
                    <span><i class="led"></i>"Explicit state"</span>
                    <span><i class="led"></i>"Verifiable"</span>
                    <a class="ghost" href="https://github.com/MoiricDev" target="_blank" rel="noopener noreferrer">"github.com/MoiricDev ->"</a>
                </div>
            </header>

            <div class="rail" role="tablist" aria-label="MoiricDev repositories" id="mrail">
                {MoiricRepo::ALL.into_iter().enumerate().map(|(i, repo)| view! {
                    <button type="button" class="rb" role="tab" data-m=repo.slug() aria-selected=if i == 0 { "true" } else { "false" }>
                        {repo.name()}
                        <small>{repo.layer_label()}</small>
                    </button>
                }).collect_view()}
            </div>

            <section class="stage">
                <div class="stage-head">
                    <h2 id="mt">"HexCore"</h2>
                    <div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center">
                        <span class="mstatus" id="mstat">"Active Development"</span>
                    </div>
                </div>
                <div class="ms" id="ms">"L1 · Sans-I/O agent runtime"</div>
                <div id="mount-moiric"><RenderSpec spec=initial_spec width=640.0 /></div>
                <div class="ctl" id="ctl"></div>
                <p class="proj-desc" id="mplain">{MoiricRepo::HexCore.plain_summary()}</p>
                <p id="md"></p>
                <p class="inv2" id="mi"></p>
                <div style="display:flex;flex-wrap:wrap;gap:10px 16px;align-items:center">
                    <a class="tl" id="mu" href="https://github.com/MoiricDev/HexCore" target="_blank" rel="noopener noreferrer">"source ->"</a>
                    <button type="button" class="ghost" id="btn-inspect-ir">"view ir"</button>
                    <a class="ghost" href="/">"<- kennedy.mosoti.dev"</a>
                </div>
            </section>

            <aside class="ledger">
                <div class="lh">
                    <span>"Ledger · hash-chained"</span>
                    <button type="button" class="ghost" id="led-clear" style="min-height:24px;padding:2px 9px">"clear"</button>
                </div>
                <div id="led"></div>
            </aside>
        </main>
    }
}
