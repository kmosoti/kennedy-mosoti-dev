//! The home page around the work stories: the hero, the terminal, and the
//! résumé sections.

use super::projects::Playground;
use super::stories::{MoreLogs, OnCall, SafeUpdates, SilentFailures, SiteMap};
use super::*;
use sim_kernel::gardener::Mood;

#[component]
pub fn KennedyView() -> impl IntoView {
    view! {
        <main id="main">
            {view! { <Hero /> }.into_any()}
            <section class="section" aria-labelledby="ask">
                <div class="wrap cols">
                    <h2 id="ask">"Ask me anything"</h2>
                    {view! { <Terminal /> }.into_any()}
                </div>
            </section>
            <div id="work">
                {view! { <OnCall /> }.into_any()}
                {view! { <SafeUpdates /> }.into_any()}
                {view! { <MoreLogs /> }.into_any()}
                {view! { <SilentFailures /> }.into_any()}
            </div>
            <section class="section" id="projects">
                <div class="wrap">
                    <h2>"Six things I build for fun"</h2>
                    {view! { <Playground on_own_page=false /> }.into_any()}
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
    let chip = |m: Mood| {
        let class = if m == Mood::Wander { "mood on" } else { "mood" };
        view! { <li class=class data-mood=m.slug()>{m.label()}</li> }
    };
    view! {
        <section class="hero">
            <div class="wrap cols intro">
                <div>
                    <h1>"Kennedy Mosoti"</h1>
                    <p class="role">"Platform & Observability Systems Engineer"</p>
                </div>
                <div>
                    <p class="lead">
                        "I'm a platform and observability engineer at NETbuilder in Plano, Texas. I build automation and monitoring software for large Linux environments: safe rollouts, log pipelines, and tracking down failures across systems. Outside work, I build open-source systems tools in Rust."
                    </p>
                    <ul class="links">
                        <li><a class="btn" href="#contact">"Get in touch"</a></li>
                        <li><a class="btn alt" href="https://www.linkedin.com/in/kennedymosoti">"LinkedIn"</a></li>
                        <li><a class="btn alt" href="https://github.com/kmosoti">"GitHub"</a></li>
                    </ul>
                </div>
            </div>
            <div class="globe needs-js" data-zone="">
                <canvas id="world" role="img" aria-label="A slowly turning planet of servers. A gardener in a space suit walks to any server that needs help, while a rubber duck in a helmet floats past."></canvas>
                <div class="wrap">
                    <div class="panel" id="mind">
                        <div class="pad">
                            <h2>"What the gardener is thinking"</h2>
                            <div class="moods">
                                <ol>{Mood::ROUND.map(chip).collect_view()}</ol>
                                <ul>{Mood::ASIDES.map(chip).collect_view()}</ul>
                            </div>
                            <p id="thought">{Mood::Wander.thought(None)}</p>
                        </div>
                        <div class="bar">
                            <p class="meta" id="say" role="status">"Spin the planet. Poke a server. Throw the duck. Click the ground to plant something."</p>
                            <button type="button" class="btn alt" id="btn-trouble">"Cause a problem"</button>
                        </div>
                    </div>
                </div>
            </div>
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
        <div class="panel term" role="region" aria-label="Ask about my work">
            <div class="term-top meta"><span>"kennedy@mosoti.dev:~"</span><span>"mood: optimistic"</span></div>
            <div class="term-log" id="term-log" role="log" tabindex="0" aria-label="Answers">
                <div class="tline cmd">"$ whoami"</div>
                <div class="tline">"Kennedy Mosoti. Platform and observability engineer. I build automation and monitoring software for Linux systems, and Rust tools on the side."</div>
                <div class="tline needs-js">"Welcome aboard. Pick a question or type your own. The answers are prewritten, so if one is missing, email me."</div>
            </div>
            <div class="term-chips needs-js">
                {questions.into_iter().map(|q| view! {
                    <button type="button" class="btn alt term-chip" data-cmd=q>{q}</button>
                }).collect_view()}
            </div>
            <form class="term-form needs-js" id="term-form">
                <span aria-hidden="true">"$"</span>
                <input class="term-input" id="term-input" type="text" aria-label="Your question" placeholder="Type a question" maxlength="200" autocomplete="off" autocapitalize="off" />
                <button type="submit" class="btn term-send">"Ask"</button>
            </form>
        </div>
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
            <div class="meta when">{when}</div>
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
        <section class="section" id="experience">
            <div class="wrap cols">
                <h2>"Experience"</h2>
                <div class="jobs">
                    <Job when="Aug 2024 to now" title="Engineer, Observability & Infrastructure, NETbuilder" body="The work stories above. I also lead investigations when incidents cross several systems, and take on-call escalations. I joined as an Associate Observability Engineer." />
                    <Job when="Jan 2024 to now" title="AI Code Evaluation Contractor, DataAnnotation" body="Occasional remote work. I review Python, JavaScript and SQL written by AI for mistakes, edge cases and clarity." />
                    <Job when="Jan to Nov 2023" title="Associate Solutions Architect, Amazon Web Services" body="Supported architecture reviews covering availability, security, scale and performance, and built cost tools for companies moving to the cloud. Based in Austin." />
                    <Job when="Dec 2022" title="B.S. in Software Engineering, University of Texas at Arlington" />
                    <Job when="May to Aug 2022" title="Software Engineering Intern, NCR Voyix" body="Built Python automation for testing mobile apps and checking releases." />
                    <Job when="Jul 2019 to May 2022" title="IT Help Desk Support, ServiceLink" body="Troubleshot enterprise application and account problems, using SQL queries and reports to track them down." />
                </div>
            </div>
        </section>
        <section class="section" id="skills">
            <div class="wrap cols">
                <h2>"Skills and certifications"</h2>
                <dl class="skills">
                    <div><dt>"Languages"</dt><dd>"Python, Bash, SQL, JavaScript, and Rust in my own time"</dd></div>
                    <div><dt>"Servers"</dt><dd>"Red Hat Linux, SaltStack, systemd, SELinux, DNF, configuration management, REST APIs"</dd></div>
                    <div><dt>"Monitoring"</dt><dd>"Splunk Enterprise, SPL, Splunk HEC, Kafka, Logstash, incident analysis, and OpenTelemetry in my own time"</dd></div>
                    <div><dt>"Cloud"</dt><dd>"AWS, VMware vRA private cloud"</dd></div>
                    <div><dt>"Certified in"</dt><dd>"AWS Solutions Architect Associate, Splunk Admin, Splunk Core Power User, Splunk Core User, Cribl User"</dd></div>
                </dl>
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
    // The duck starts at the last one, which is where the page is heading.
    let start = fields.len() - 1;
    view! {
        <section class="section" id="heading">
            <div class="wrap cols">
                <h2>"Where I've been, and where I'm heading"</h2>
                <div>
                    <div class="needs-js" id="sky">
                        {fields.iter().enumerate().map(|(i, (name, ..))| view! {
                            <button type="button" class="pick" data-planet=i aria-pressed=(i == start).to_string()>
                                <span inner_html=art::field_planet(i)></span>
                                {*name}
                            </button>
                        }).collect_view()}
                        <div id="ship" aria-hidden="true" inner_html=art::ship()></div>
                    </div>
                    <div id="skies" aria-live="polite">
                        {fields.into_iter().enumerate().map(|(i, (name, done, next))| view! {
                            <div class="field" data-panel=name hidden=i != start>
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
            </div>
        </section>
    }
}
