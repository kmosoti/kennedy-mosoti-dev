/// In demos and diagrams colour carries meaning: green is healthy, blue is in
/// progress, red is broken. Yellow is the brand colour, ink draws everything
/// else, and coral is reserved for the duck and its friends.
pub const SITE_CSS: &str = r#"
@font-face { font-family: 'Schibsted Grotesk'; font-weight: 400 900; font-style: normal; font-display: swap; src: url('/fonts/schibsted-grotesk.woff2') format('woff2'); }
@font-face { font-family: 'Inconsolata'; font-weight: 400 700; font-style: normal; font-display: swap; src: url('/fonts/inconsolata.woff2') format('woff2'); }
@font-face { font-family: 'Unbounded'; font-weight: 200 900; font-style: normal; font-display: swap; src: url('/fonts/unbounded.woff2') format('woff2'); }
:root { color-scheme: light dark; }
#shell {
  --bg: light-dark(#ffffff, #17181a); --panel: light-dark(#f1f2f4, #222427);
  --line: light-dark(#d3d6da, #3b3e43); --text: light-dark(#17181a, #f1f1ef); --mut: light-dark(#4a4e55, #b9bcc2);
  --hero: light-dark(#ffd21f, #222427); --mark: light-dark(#17181a, #ffd21f);
  --accent: light-dark(#197a48, #57c98e); --studio: light-dark(#1f5fcc, #86b0ff); --bad: light-dark(#c42b2b, #ff8078);
  --coral: light-dark(#f2643d, #ff8a66); --feather: #ffd21f; --glass: light-dark(rgba(255,255,255,.88), rgba(255,255,255,.12));
  --display: 'Unbounded', 'Schibsted Grotesk', system-ui, sans-serif;
  --sans: 'Schibsted Grotesk', system-ui, sans-serif; --mono: 'Inconsolata', ui-monospace, monospace;
  color-scheme: light dark; min-height: 100dvh; background: var(--bg); color: var(--text); font: 400 18px/1.55 var(--sans);
}
#shell[data-theme="light"] { color-scheme: light; }
#shell[data-theme="dark"] { color-scheme: dark; }
*, *::before, *::after { box-sizing: border-box; }
html { scroll-behavior: smooth; -webkit-text-size-adjust: 100%; }
body { margin: 0; }
button, input { font: inherit; color: inherit; }
a { color: inherit; text-underline-offset: .18em; text-decoration-thickness: 1px; }
a:hover { text-decoration-thickness: 3px; }
:focus-visible { outline: 3px solid var(--studio); outline-offset: 3px; }
h1, h2, h3, p, dl, dd, ul { margin: 0; }
h2 { font-family: var(--display); font-weight: 700; font-size: clamp(24px, 3vw, 36px); line-height: 1.2; letter-spacing: -.03em; text-wrap: balance; }
h3 { font-weight: 700; font-size: 20px; line-height: 1.3; }
.wrap { max-width: 1120px; margin: 0 auto; padding-inline: 24px; }
.btn { background: var(--text); color: var(--bg); border: 2px solid var(--text); border-radius: 4px; padding: 8px 16px; min-height: 44px; font-weight: 600; font-size: 16px; cursor: pointer; }
.btn.alt { background: transparent; color: var(--text); }
.btn:hover { text-decoration: underline; }
.btns { display: flex; flex-wrap: wrap; gap: 10px; }

.top { background: var(--hero); }
.nav { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 24px; padding-block: 14px; font-size: 16px; font-weight: 600; }
.nav a { text-decoration: none; padding-block: 8px; }
.nav a:hover, .nav a[aria-current] { text-decoration: underline; text-decoration-thickness: 3px; }
.nav .home { margin-right: auto; }
.nav button { background: none; border: 0; padding: 8px 0; cursor: pointer; font-weight: 600; }
.nav button:hover { text-decoration: underline; }

.hero { background: var(--hero); padding-block: 24px 0; overflow: hidden; }
.hero .wrap { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 32px 56px; align-items: end; }
.hero h1 { color: var(--mark); font-family: var(--display); font-weight: 800; font-size: clamp(44px, 6.6vw, 86px); line-height: 1; letter-spacing: -.05em; margin-left: -.03em; }
.role { font-weight: 700; font-size: 18px; margin-top: 24px; }
.lead { font-size: 21px; line-height: 1.45; margin-top: 8px; max-width: 32em; text-wrap: pretty; }
.links { display: flex; flex-wrap: wrap; gap: 4px 22px; list-style: none; padding: 0; margin-top: 24px; font-weight: 600; }
.links a { display: inline-block; padding-block: 6px; }

.term { background: #17181a; color: #f1f1ef; border-radius: 20px; color-scheme: dark; font: 16px/1.5 var(--mono); min-width: 0; }
#shell .term :focus-visible { outline-color: #ffd21f; }
.term-top { display: flex; justify-content: space-between; gap: 12px; padding: 12px 18px; border-bottom: 1px solid #3b3e43; color: #b9bcc2; }
.term-log { height: 230px; overflow-y: auto; padding: 16px 18px; display: flex; flex-direction: column; gap: 6px; overflow-wrap: anywhere; }
.tline.cmd { color: #ffd21f; }
.tline.cmd:not(:first-child) { margin-top: 10px; }
.tline.warn { color: #ff8078; }
.term-chips { display: flex; flex-wrap: wrap; gap: 8px; padding: 4px 18px 16px; }
.term-chip { background: #2e3135; border: 0; border-radius: 4px; padding: 7px 11px; min-height: 36px; font-size: 16px; cursor: pointer; }
.term-chip:hover { background: #ffd21f; color: #17181a; }
.term-form { display: flex; align-items: center; gap: 10px; border-top: 1px solid #3b3e43; padding: 6px 8px 6px 18px; }
.term-input { flex: 1; min-width: 0; background: none; border: 0; padding: 10px 0; }
.term-input::placeholder { color: #a3a7ae; opacity: 1; }
#shell .term-input:focus { outline: none; }
.term-form:focus-within { box-shadow: inset 0 0 0 2px #ffd21f; border-radius: 0 0 20px 20px; }
.term-send { background: none; border: 0; padding: 10px; min-height: 44px; cursor: pointer; font-weight: 700; color: #ffd21f; }
.needs-js { visibility: hidden; }
.js .needs-js { visibility: visible; }

.story { padding-block: 72px; border-bottom: 1px solid var(--line); scroll-margin-top: 16px; }
.story p { max-width: 36em; margin-top: 16px; text-wrap: pretty; }
.split { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 32px 56px; align-items: start; }
details { margin-top: 20px; max-width: 42em; }
summary { cursor: pointer; font-weight: 600; padding-block: 8px; text-decoration: underline; text-underline-offset: .18em; text-decoration-thickness: 1px; }
details p { font-size: 17px; margin-top: 6px; color: var(--mut); }

.demo { margin-top: 32px; }
.split .demo { margin-top: 0; }
.status-row { display: flex; align-items: flex-end; gap: 14px; min-height: 74px; margin-bottom: 14px; }
.status-row svg { width: 72px; flex: none; display: none; }
.demo[data-state="broken"] .status-row svg { display: block; }
.demo-status { font-weight: 700; font-size: 20px; line-height: 1.35; margin: 0 !important; max-width: none !important; }
#fleet { display: block; width: 100%; aspect-ratio: 107 / 28; margin-bottom: 16px; }
.key { display: flex; flex-wrap: wrap; gap: 4px 20px; list-style: none; padding: 0; margin-top: 14px; font-size: 16px; color: var(--mut); }
.key i, .tally i, .units i { display: inline-block; width: 12px; height: 12px; background: var(--line); }
.key i { margin-right: 8px; }
i.ok { background: var(--accent) !important; } i.mid { background: var(--studio) !important; } i.no { background: var(--bad) !important; }
.tallies { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 32px 56px; margin-top: 32px; }
.tally { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 10px; max-width: 332px; }
.units { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
.unit { width: 30px; }
.units i { width: 14px; height: 14px; background: var(--text); }
.facts { display: grid; gap: 28px; }
.facts dt { font-weight: 700; }

.section { padding-block: 72px 0; scroll-margin-top: 16px; }
.jobs { margin-top: 32px; }
.job { display: grid; grid-template-columns: 200px minmax(0, 1fr); gap: 4px 32px; padding-block: 22px; border-top: 1px solid var(--line); }
.job .when { color: var(--mut); }
.job p { max-width: 38em; margin-top: 4px; }
.skills { display: grid; grid-template-columns: 200px minmax(0, 1fr); gap: 14px 32px; margin-top: 32px; }
.skills dt { font-weight: 700; }
.foot { margin-top: 88px; background: var(--hero); padding-block: 48px; }
.foot .wrap { display: flex; align-items: center; justify-content: space-between; gap: 24px; }
.foot h2 { color: var(--mark); margin-bottom: 14px; }
.foot .duck-solo { width: clamp(84px, 14vw, 150px); }
.foot a.mail { font-weight: 700; font-size: clamp(20px, 2.6vw, 28px); overflow-wrap: anywhere; }

/* Project page */
.mhead { background: var(--hero); padding-block: 32px 48px; }
.mhead h1 { color: var(--mark); font-family: var(--display); font-weight: 800; font-size: clamp(34px, 5.4vw, 68px); line-height: 1.05; letter-spacing: -.05em; }
.lost { min-height: calc(100dvh - 68px); }
.lost .drifting { margin-top: 24px; }

/* Planet */
[hidden] { display: none !important; }
canvas { display: block; width: 100%; }
.say { min-height: 3.1em; margin-block: 14px; font-weight: 700; }
#world { height: clamp(330px, 34vw, 480px); touch-action: pan-y; }
.mind h2 { font: 700 18px/1.3 var(--sans); letter-spacing: 0; }
.mind ol, .mind ul { list-style: none; margin: 12px 0 0; padding: 0; display: flex; flex-wrap: wrap; gap: 8px 22px; }
.mind ul { gap: 8px; margin-top: 8px; }
.mind li { position: relative; border: 2px solid var(--text); border-radius: 99px; padding: 5px 10px; font-size: 16px; line-height: 1.5; font-weight: 600; transition: background .2s, transform .3s cubic-bezier(.3, 1.8, .5, 1); }
.mind ul li { border-style: dashed; }
.mind ol li:not(:last-child)::after { content: ""; position: absolute; left: calc(100% + 5px); top: 50%; width: 12px; border-top: 2px solid var(--text); }
.mind li.on { background: var(--text); color: var(--hero); transform: scale(1.08); }
#thought { margin-top: 14px; min-height: 3.1em; }
.ask .term { margin-top: 28px; }
.ask { padding-bottom: 72px; }

/* On call */
.night { color-scheme: dark; background: var(--bg); color: var(--text); border: 0; }
.late { display: flex; justify-content: space-between; align-items: flex-end; gap: 24px; }
#clock { flex: none; font: 700 clamp(44px, 9vw, 104px)/.9 var(--mono); color: #ffd21f; font-variant-numeric: tabular-nums; }
#tube { height: 250px; margin-top: 22px; }
#news { font-size: 21px; line-height: 1.4; min-height: 5.7em; max-width: 34em; margin-top: 10px; }
.moves { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 28px 56px; margin-block: 16px; }
.moves .btns { margin-top: 12px; }
.btn.fix { background: #ffd21f; border-color: #ffd21f; color: #17181a; }
.btn[aria-disabled="true"] { opacity: .55; cursor: default; text-decoration: line-through; }
#answer { border-top: 3px solid #ffd21f; padding-top: 22px; margin-top: 28px; }
.js #answer:not(.open) { display: none; }
#shell #answer:focus { outline: none; }

/* Playground and maps */
.play { padding-block: 72px; background: var(--panel); border-bottom: 1px solid var(--line); scroll-margin-top: 0; }
#demo-tabs { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 8px; margin-top: 26px; }
#demo-tabs button { background: none; border: 0; border-top: 5px solid var(--line); text-align: left; padding: 10px 4px; cursor: pointer; line-height: 1.3; }
#demo-tabs .orb { width: 48px; margin-bottom: 4px; }
#demo-tabs b { display: block; font-size: 18px; font-weight: 600; }
#demo-tabs small { font-size: 16px; color: var(--mut); }
#demo-tabs button:hover b { text-decoration: underline; }
#demo-tabs button[aria-pressed="true"] { border-color: var(--text); }
#demo-tabs button[aria-pressed="true"] b { font-weight: 800; }
.about { display: grid; grid-template-columns: auto minmax(0, 38em); gap: 8px 36px; align-items: baseline; margin: 30px 0 18px; }
.about h3 { font: 700 28px/1.1 var(--display); letter-spacing: -.04em; }
.about p { font-size: 20px; line-height: 1.45; }
#demo { aspect-ratio: 1000 / 380; background: light-dark(#ffd21f, #17181a); border-radius: 20px; touch-action: manipulation; }
.tell { font-size: 21px; font-weight: 700; line-height: 1.4; min-height: 2.9em; margin: 20px 0 12px !important; max-width: 36em; }
.how { margin-top: 36px; }
#flow { height: 170px; margin-top: 8px; }
#map { height: clamp(400px, 42vw, 480px); margin-top: 26px; }
.note { font-size: 16px; color: var(--mut); }
.map { background: var(--hero); padding-block: 72px; overflow: hidden; }
#sky { position: relative; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin-top: 84px; }
#sky button { background: none; border: 0; padding: 0 0 8px; font-weight: 700; border-radius: 8px; cursor: pointer; }
#sky button:nth-of-type(even) { margin-block: 46px -46px; }
#sky button svg { width: min(100%, 150px); margin: 0 auto 10px; transition: transform .35s cubic-bezier(.3, 1.7, .5, 1); }
#sky button:hover svg, #sky button[aria-pressed="true"] svg { transform: scale(1.1) rotate(-6deg); }
#sky button[aria-pressed="true"] { text-decoration: underline; text-decoration-thickness: 4px; text-underline-offset: .25em; }
#ship { position: absolute; left: 0; top: 0; width: 84px; pointer-events: none; }
.flame { transform-origin: -46px 0; transform: scaleX(var(--thrust, 0)); }
#skies { margin-top: 84px; min-height: 170px; }
.field { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 20px 56px; }
.field + .field { margin-top: 28px; }
.field ul { padding-left: 1.1em; margin-top: 8px; }
.field p { margin-top: 8px; }

/* Project cards */
.pj { font-weight: 700; text-decoration: underline dotted 2px; }
.pj:hover { text-decoration-style: solid; text-decoration-thickness: 2px; }
#card { position: absolute; z-index: 9; width: min(340px, calc(100vw - 24px)); background: var(--bg); color: var(--text); border: 3px solid var(--text); border-radius: 14px; padding: 18px 20px 20px; font-size: 17px; line-height: 1.45; }
#card h3 { font: 700 22px/1.2 var(--display); letter-spacing: -.04em; }
#card-tag { font-weight: 700; margin-top: 4px; }
#card-story { margin: 8px 0 16px; }
a.btn { display: inline-flex; align-items: center; text-decoration: none; }

/* Artwork */
.art { display: block; overflow: visible; fill: none; stroke: var(--text); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }
.scene { margin-top: 8px; }
.scene .art { width: 100%; height: clamp(230px, 23vw, 400px); overflow: hidden; }
.art .body, .art .planet { fill: var(--bg); }
.art .moon, .art .can { fill: var(--coral); }
.art .visor { fill: var(--coral); }
.art .glass { fill: var(--glass); }
.art .feather { fill: var(--feather); }
.art .beak { fill: var(--coral); }
.art .ink, .art .dot { fill: var(--text); stroke: none; }
.art .glint { stroke: #fff; }
.art .lamp { fill: var(--accent); stroke: none; animation: blink 4s steps(1) infinite; animation-delay: calc(var(--n) * -.9s); }
.art .star { stroke-width: 2.5; animation: twinkle 5s ease-in-out infinite; animation-delay: calc(var(--n) * -1.3s); }
.art .drops { stroke: var(--studio); }
.art text { fill: var(--text); stroke: none; font: 700 23px var(--sans); }
.float { animation: float 7s ease-in-out infinite; }
.float.slow { animation-duration: 13s; }
.drifting { width: 100%; max-width: 440px; }
.orb2 .moon, .orb5 .moon { fill: var(--feather); } .orb1 .moon, .orb4 .moon { fill: var(--panel); }
@keyframes float { 50% { translate: 0 -12px; } }
@keyframes blink { 80% { opacity: .15; } }
@keyframes twinkle { 50% { opacity: .2; } }

@media (max-width: 860px) {
  .hero { padding-block: 16px 0; }
  .foot .wrap { flex-direction: column-reverse; align-items: flex-start; }
  .hero .wrap, .split { grid-template-columns: minmax(0, 1fr); }
  .story, .play, .map { padding-block: 52px; }
  #demo-tabs { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  .section { padding-top: 52px; }
}
/* The planet comes before the gardener's thoughts on a phone. */
@media (max-width: 700px) {
  .hero { display: flex; flex-direction: column; }
  .hero .wrap { display: contents; }
  .hero .wrap > div { padding-inline: 18px; }
  #world { order: 1; }
  .mind { order: 2; background: var(--bg); padding-block: 22px 34px; }
  .mind li.on { color: var(--bg); }
  .about, .moves, .field { grid-template-columns: minmax(0, 1fr); }
  #demo-tabs { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  #demo { aspect-ratio: 400 / 440; border-radius: 14px; }
  #flow { height: 150px; }
  #map { height: 640px; }
  #tube { height: 200px; }
  .late { flex-direction: column-reverse; align-items: flex-start; gap: 14px; }
  #sky { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 56px 12px; margin-top: 76px; }
  #sky button svg { width: 104px; }
  #sky button:nth-of-type(even) { margin-block: 0; }
  #skies { margin-top: 32px; min-height: 340px; }
}
@media (max-width: 560px) {
  .wrap { padding-inline: 18px; }
  .nav { gap: 0 18px; }
  .nav .home { flex: 1 1 60%; order: -2; }
  .nav button { order: -1; }
  #fleet { aspect-ratio: 59 / 51; }
  .job, .skills { grid-template-columns: minmax(0, 1fr); gap: 4px; }
  .skills dd { margin-bottom: 14px; }
  .tallies { gap: 20px; }
}
@media (prefers-reduced-motion: reduce) { html { scroll-behavior: auto; } .art, .art * { animation: none !important; } .mind li, #sky svg { transition: none !important; } }
"#;
