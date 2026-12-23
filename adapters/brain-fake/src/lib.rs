#![forbid(unsafe_code)]

use web_ports::{BrainReply, BrainRequest, CharacterBrain, CitationRef, EvidenceClass};

/// Offline responder: scores each prewritten answer against the words in the
/// question and returns the best match, or says plainly that it has none.
#[derive(Debug, Default, Clone, Copy)]
pub struct FakeBrain;

const MIN_SCORE: u32 = 2;

struct Topic {
    id: &'static str,
    title: &'static str,
    url: &'static str,
    evidence: EvidenceClass,
    answer: &'static str,
    /// Whole words or phrases, lowercase with punctuation removed.
    cues: &'static [(&'static str, u32)],
}

const NO_CLIENT_DETAILS: &str =
    "I don't have details I can share about clients. I can tell you about the work itself, though.";
const NO_MATCH: &str = "I don't have details on that here. Try asking what I do, where I've worked, what I'm good at, or about one of my projects. For anything else, email me at kennedy.rmosoti@gmail.com.";
const EMPTY: &str =
    "Ask me what I do, where I've worked, what I'm good at, or about one of my projects.";

/// Earlier topics win ties.
const TOPICS: &[Topic] = &[
    project(
        "repo:hexcore",
        "HexCore source",
        "https://github.com/MoiricDev/HexCore",
        "HexCore makes an AI coding assistant prove its fix works. A test has to fail before the fix and pass after it. Under the hood it's a Rust state machine that does no input or output of its own.",
        &[("hexcore", 5)],
    ),
    project(
        "repo:milieu",
        "Milieu source",
        "https://github.com/MoiricDev/Milieu",
        "Milieu is the screen where a person reviews and approves what an AI assistant wants to do. It works in a terminal or a browser, and connects to HexCore.",
        &[("milieu", 5)],
    ),
    project(
        "repo:nomos",
        "Nomos source",
        "https://github.com/MoiricDev/Nomos",
        "Nomos keeps Linux servers set up the way you asked. It compares each server with a written description, fixes the differences, then checks that the fix worked.",
        &[("nomos", 5)],
    ),
    project(
        "repo:fabrico11y",
        "FabricO11y source",
        "https://github.com/MoiricDev/FabricO11y",
        "FabricO11y collects activity records from servers. Each server keeps its own copy first, so nothing is lost if the network drops.",
        &[("fabrico11y", 5), ("fabric", 5), ("spindle", 5)],
    ),
    project(
        "repo:realms",
        "Realms source",
        "https://github.com/MoiricDev/Realms",
        "Realms publishes technical documents where every claim has to link to its evidence. A claim without a source is rejected.",
        &[("realms", 5), ("monograph", 5), ("monographs", 5)],
    ),
    project(
        "repo:hephaestus",
        "Hephaestus source",
        "https://github.com/MoiricDev/Hephaestus",
        "Hephaestus stores the history of a code project for the Jujutsu version control tool. It keeps one copy of repeated data and a permanent record of every check. It's an early release, v0.1.0-alpha.1.",
        &[("hephaestus", 5), ("jj", 5), ("jujutsu", 5)],
    ),
    work(
        "rec:repave",
        "The frozen rebuilds",
        "/#frozen-rebuilds",
        "Server rebuilds were freezing for more than 90 minutes. One program was sending messages and the other never read them, so both ended up waiting forever. I made the second program read as it went and tightened up the retries. Failures went from 18 of 63 to 4 of 67 over comparable 30-day windows.",
        &[
            ("pipe", 4),
            ("deadlock", 4),
            ("repave", 4),
            ("90", 4),
            ("rebuild", 3),
            ("rebuilds", 3),
            ("froze", 3),
            ("frozen", 3),
            ("freezing", 3),
            ("stall", 3),
            ("stalled", 3),
            ("bug", 2),
            ("hang", 2),
            ("stuck", 2),
        ],
    ),
    work(
        "rec:forwarder",
        "Safe updates",
        "/#safe-updates",
        "I split one large SaltStack configuration into smaller pieces and rolled it out across more than 3,000 Red Hat Linux servers. Each change went to a small test group first, then out in waves, with systemd, SELinux and patch checks along the way.",
        &[
            ("salt", 4),
            ("saltstack", 4),
            ("forwarder", 4),
            ("forwarders", 4),
            ("rhel", 4),
            ("selinux", 4),
            ("canary", 4),
            ("rollout", 4),
            ("rollouts", 4),
            ("systemd", 3),
            ("servers", 2),
            ("fleet", 2),
            ("update", 2),
            ("updates", 2),
            ("linux", 2),
        ],
    ),
    work(
        "rec:splunk",
        "Room for more logs",
        "/#more-logs",
        "Splunk is where the servers' activity records are stored and searched. I added 14 machines for storage and 2 for searching, scripted search-filter policy updates across more than 3,000 Splunk roles, and built 23 automatic checks that every dashboard has to pass before it goes live.",
        &[
            ("splunk", 4),
            ("indexer", 4),
            ("indexers", 4),
            ("dashboard", 4),
            ("dashboards", 4),
            ("logs", 3),
            ("topology", 3),
            ("scale out", 3),
            ("scale", 1),
        ],
    ),
    work(
        "rec:logstash",
        "Catching silent failures",
        "/#silent-failures",
        "I went through 25,234 automation events to find where Logstash and Kafka settings no longer matched what they should be. Then I set up regular checks on which servers are covered, whether monitoring is running, and which security certificates are about to expire.",
        &[
            ("logstash", 4),
            ("kafka", 4),
            ("drift", 4),
            ("watcher", 4),
            ("expiry", 4),
            ("expiring", 4),
            ("certificate expiry", 5),
            ("expiring certificates", 5),
            ("security certificate", 4),
            ("security certificates", 4),
            ("monitoring", 3),
        ],
    ),
    about(
        "rec:aws",
        "Experience",
        "/#experience",
        "I was an Associate Solutions Architect at Amazon Web Services in Austin from January to November 2023. I supported architecture reviews covering availability, security, scale and performance, and built cost tools for companies moving to the cloud.",
        &[("aws", 3), ("amazon", 3), ("architect", 3)],
    ),
    about(
        "rec:skills",
        "Skills",
        "/#skills",
        "I mostly work with Python, Bash, SQL, Linux, SaltStack and Splunk. I also use Kafka, Logstash and AWS, and write Rust in my own time. I'm certified in AWS (Solutions Architect Associate), Splunk (Admin, Power User and User) and Cribl (User).",
        &[
            ("skill", 4),
            ("skills", 4),
            ("good at", 4),
            ("certified", 4),
            ("certification", 4),
            ("certifications", 4),
            ("certificate", 4),
            ("certificates", 4),
            ("certs", 4),
            ("cribl", 4),
            ("languages", 4),
            ("tech stack", 4),
            ("tools", 2),
            ("technologies", 3),
            ("python", 3),
            ("bash", 3),
            ("sql", 3),
            ("javascript", 3),
            ("rust", 3),
        ],
    ),
    about(
        "rec:education",
        "Education",
        "/#experience",
        "I have a B.S. in Software Engineering from the University of Texas at Arlington, finished in December 2022.",
        &[
            ("education", 4),
            ("degree", 4),
            ("university", 4),
            ("college", 4),
            ("school", 4),
            ("study", 3),
            ("studied", 3),
        ],
    ),
    about(
        "rec:career",
        "Experience",
        "/#experience",
        "I'm an Engineer in observability and infrastructure at NETbuilder in Plano, Texas, where I've been since August 2024. I also review AI-written code now and then for DataAnnotation. Before that I worked at AWS, NCR Voyix and ServiceLink.",
        &[
            ("experience", 4),
            ("career", 4),
            ("netbuilder", 4),
            ("worked", 3),
            ("employer", 3),
            ("job history", 4),
            ("background", 3),
            ("history", 2),
            ("dataannotation", 4),
            ("ai work", 4),
            ("work with ai", 4),
            ("ai code", 4),
            ("ncr", 4),
            ("servicelink", 4),
        ],
    ),
    about(
        "rec:resume",
        "Start an email",
        "mailto:kennedy.rmosoti@gmail.com?subject=Resume%20request",
        "I send my résumé on request. Email me at kennedy.rmosoti@gmail.com and I'll reply with a link.",
        &[("resume", 5), ("résumé", 5), ("cv", 5)],
    ),
    about(
        "rec:contact",
        "Start an email",
        "mailto:kennedy.rmosoti@gmail.com",
        "Email is best: kennedy.rmosoti@gmail.com. I'm also on LinkedIn at linkedin.com/in/kennedymosoti.",
        &[
            ("contact", 4),
            ("email", 4),
            ("reach", 4),
            ("linkedin", 4),
            ("hire", 4),
            ("hiring", 4),
            ("available", 3),
            ("availability", 3),
            ("get in touch", 4),
            ("talk", 2),
        ],
    ),
    project(
        "rec:projects",
        "See the projects",
        "/moiric",
        "Outside work I build six open-source tools in Rust: HexCore, Milieu, Nomos, FabricO11y, Realms and Hephaestus. Ask me about any of them, or try the demos.",
        &[
            ("project", 4),
            ("projects", 4),
            ("moiric", 4),
            ("moiricdev", 4),
            ("open source", 4),
            ("ai tools", 4),
            ("ai assistant", 4),
            ("ai coding", 4),
            ("github", 3),
            ("repos", 4),
        ],
    ),
    about(
        "rec:about",
        "Read about my work",
        "/#work",
        "I'm Kennedy Mosoti, a platform and observability engineer at NETbuilder in Plano, Texas. I build automation and monitoring software for large Linux environments (safe rollouts, log pipelines, and root-cause debugging), and I write open-source systems tools in Rust outside work.",
        &[
            ("whoami", 4),
            ("who are you", 4),
            ("your name", 3),
            ("focus", 3),
            ("what do you do", 4),
            ("your job", 4),
            ("your work", 2),
            ("about you", 4),
            ("about yourself", 4),
            ("kennedy", 2),
        ],
    ),
];

/// Small talk. Only consulted when no real topic matches, so a joke can never
/// replace a fact.
const ASIDES: &[(&[&str], &str)] = &[
    (
        &["duck", "ducks", "quack"],
        "The duck is our most senior engineer. You explain the problem out loud, it says nothing, and halfway through you realize what you did wrong. Flawless record.",
    ),
    (
        &["joke", "jokes", "funny"],
        "A server walks into a bar. The other 2,999 wait outside to see how it goes.",
    ),
    (
        &["tea", "teapot", "teapots", "coffee"],
        "Please don't say that word near the servers. Thirty of them are only just over it.",
    ),
    (
        &["42", "meaning of life"],
        "I've checked thousands of servers for the meaning of life. So far it's mostly expired certificates, but morale is high.",
    ),
    (
        &["sudo", "root"],
        "You already have full permission to have a nice day.",
    ),
    (
        &["alien", "aliens", "ufo"],
        "If they're out there, their servers need updating too. I look forward to working with them.",
    ),
    (
        &["ai", "robot", "chatbot", "human"],
        "No AI in here. Just prewritten answers and a duck.",
    ),
    (
        &["hello", "hi", "hey", "howdy"],
        "Hello, and welcome aboard. Ask me about my work, or say hi to the duck.",
    ),
    (
        &["thanks", "thank you", "cheers"],
        "Any time. The duck says you're welcome.",
    ),
    (
        &["bye", "goodbye", "exit", "quit"],
        "Safe travels. The airlock is the little cross at the top of the tab.",
    ),
];

const fn topic(
    evidence: EvidenceClass,
    id: &'static str,
    title: &'static str,
    url: &'static str,
    answer: &'static str,
    cues: &'static [(&'static str, u32)],
) -> Topic {
    Topic {
        id,
        title,
        url,
        evidence,
        answer,
        cues,
    }
}

const fn project(
    id: &'static str,
    title: &'static str,
    url: &'static str,
    answer: &'static str,
    cues: &'static [(&'static str, u32)],
) -> Topic {
    topic(EvidenceClass::Independent, id, title, url, answer, cues)
}

const fn work(
    id: &'static str,
    title: &'static str,
    url: &'static str,
    answer: &'static str,
    cues: &'static [(&'static str, u32)],
) -> Topic {
    topic(EvidenceClass::Production, id, title, url, answer, cues)
}

const fn about(
    id: &'static str,
    title: &'static str,
    url: &'static str,
    answer: &'static str,
    cues: &'static [(&'static str, u32)],
) -> Topic {
    topic(EvidenceClass::Prior, id, title, url, answer, cues)
}

/// Lowercases and collapses everything but letters and digits to single
/// spaces, padded so that `" cue "` only ever matches whole words.
fn normalize(question: &str) -> String {
    let lower = question.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    format!(" {} ", words.join(" "))
}

fn score(topic: &Topic, text: &str) -> u32 {
    topic
        .cues
        .iter()
        .filter(|(cue, _)| text.contains(&format!(" {cue} ")))
        .map(|(_, weight)| weight)
        .sum()
}

impl CharacterBrain for FakeBrain {
    fn respond(&self, req: &BrainRequest) -> BrainReply {
        let text = normalize(&req.question);
        if text.trim().is_empty() {
            return uncited(EMPTY);
        }
        if [" client ", " clients ", " customer ", " customers "]
            .iter()
            .any(|w| text.contains(w))
        {
            return uncited(NO_CLIENT_DETAILS);
        }
        let mut best: Option<(&Topic, u32)> = None;
        for topic in TOPICS {
            let s = score(topic, &text);
            if s >= MIN_SCORE && best.is_none_or(|(_, top)| s > top) {
                best = Some((topic, s));
            }
        }
        let Some((topic, _)) = best else {
            let aside = ASIDES
                .iter()
                .find(|(cues, _)| cues.iter().any(|c| text.contains(&format!(" {c} "))));
            return uncited(aside.map_or(NO_MATCH, |(_, answer)| answer));
        };
        BrainReply {
            answer: String::from(topic.answer),
            evidence: topic.evidence,
            citations: vec![CitationRef {
                id: String::from(topic.id),
                title: String::from(topic.title),
                url: String::from(topic.url),
                evidence: topic.evidence,
            }],
        }
    }
}

fn uncited(answer: &str) -> BrainReply {
    BrainReply {
        answer: String::from(answer),
        evidence: EvidenceClass::Independent,
        citations: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(question: &str) -> BrainReply {
        FakeBrain.respond(&BrainRequest {
            question: String::from(question),
        })
    }

    fn topic_for(question: &str) -> String {
        ask(question)
            .citations
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default()
    }

    #[test]
    fn grounds_known_and_rejects_unknown_queries() {
        let rep = ask("Tell me about HexCore");
        assert_eq!(rep.evidence, EvidenceClass::Independent);
        assert_eq!(rep.citations.len(), 1);
        assert_eq!(rep.citations[0].id, "repo:hexcore");

        let prod = ask("What happened with the pipe deadlock?");
        assert_eq!(prod.evidence, EvidenceClass::Production);

        let certs = ask("What are your certifications and skills?");
        assert_eq!(certs.citations[0].id, "rec:skills");

        let unk = ask("What is your private client name?");
        assert!(unk.answer.starts_with("I don't have details"));
        assert!(unk.citations.is_empty());
    }

    #[test]
    fn answers_the_questions_visitors_actually_type() {
        for (question, id) in [
            ("whoami", "rec:about"),
            ("focus", "rec:about"),
            ("What do you do?", "rec:about"),
            ("experience", "rec:career"),
            ("Where have you worked?", "rec:career"),
            ("what did you do at AWS?", "rec:aws"),
            ("Are you AWS certified?", "rec:skills"),
            ("What are you good at?", "rec:skills"),
            ("skills", "rec:skills"),
            ("resume", "rec:resume"),
            ("Can I see your résumé?", "rec:resume"),
            ("contact", "rec:contact"),
            ("are you available for hire?", "rec:contact"),
            ("How do I reach you?", "rec:contact"),
            ("What was the 90-minute bug?", "rec:repave"),
            ("How did you track expiring certificates?", "rec:logstash"),
            ("What AI work have you done?", "rec:career"),
            ("did you go to college", "rec:education"),
            ("projects", "rec:projects"),
        ] {
            assert_eq!(topic_for(question), id, "{question}");
        }
    }

    #[test]
    fn small_talk_never_displaces_a_fact() {
        assert!(ask("Who is the duck?").answer.contains("senior engineer"));
        assert!(ask("Tell me a joke").answer.contains("2,999"));
        assert!(ask("Are you an AI?").answer.contains("No AI in here"));
        assert_eq!(ask("Who is your client's name?").answer, NO_CLIENT_DETAILS);
        assert_eq!(topic_for("hi, where have you worked?"), "rec:career");
        assert_eq!(topic_for("hey, do you build AI projects?"), "rec:projects");
    }

    #[test]
    fn does_not_guess_from_a_weak_or_partial_word() {
        for question in [
            "how do you scale a team?",
            "do you know kubernetes?",
            "what is your favourite food",
            "asdf",
        ] {
            assert_eq!(topic_for(question), "", "{question}");
        }
    }
}
