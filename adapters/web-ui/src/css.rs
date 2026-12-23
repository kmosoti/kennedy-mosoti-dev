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
.hero .wrap { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 56px; align-items: center; }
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
.result { font-weight: 700; }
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
.projects { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 32px 56px; margin-top: 32px; }
.projects p { margin-top: 4px; }
.projects .links { margin-top: 6px; }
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
.mgrid { display: grid; grid-template-columns: 240px minmax(0, 1fr); gap: 56px; padding-block: 48px 0; align-items: start; }
.rail { display: flex; flex-direction: column; }
.rb { display: grid; grid-template-columns: 48px 1fr; gap: 0 10px; align-items: center; text-align: left; background: none; border: 0; border-left: 6px solid transparent; padding: 10px 14px; cursor: pointer; font-weight: 700; line-height: 1.3; }
.rb .orb { width: 48px; grid-row: 1 / 3; }
.rb span { align-self: end; }
.rb small { align-self: start; font-weight: 400; font-size: 16px; color: var(--mut); }
.rb:hover { background: var(--panel); }
.rb[aria-pressed="true"] { background: var(--panel); border-color: #ffd21f; }
.stage p { max-width: 38em; }
#mplain { font-size: 21px; line-height: 1.45; margin-top: 10px; }
.mstatus { color: var(--mut); margin-top: 8px; }
#mount-moiric { margin-top: 28px; display: grid; gap: 12px; }
#ctl { margin-top: 16px; min-height: 44px; }
.log { margin-top: 32px; }
#led { margin-top: 8px; max-height: 210px; overflow-y: auto; font-size: 17px; }
#led div { padding-block: 4px; }
#led div:not(:first-child) { color: var(--mut); }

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

/* Diagrams */
.t1-wrap, .t2-wrap { background: var(--panel); border-radius: 6px; padding: 18px; min-width: 0; }
.t1-head { font-weight: 600; font-size: 17px; line-height: 1.4; margin-bottom: 14px; }
.t1-matrix + .t1-head { font-weight: 400; margin: 14px 0 0; }
.t1-layers { display: grid; grid-template-columns: var(--layer-cols, 1fr 1.5fr 1fr); gap: 8px; }
.t1-band, .t1-node { flex: 1 1 0; min-width: 0; background: var(--bg); border-top: 5px solid var(--line); padding: 12px; font-size: 16px; line-height: 1.35; display: flex; flex-direction: column; gap: 3px; }
[data-tone="accent"] { --tone: var(--accent); } [data-tone="studio"] { --tone: var(--studio); } [data-tone="bad"] { --tone: var(--bad); }
.t1-band, .t1-node { border-color: var(--tone, var(--line)); }
.t1-band strong, .t1-node-title { font-weight: 700; }
.t1-pipe { display: flex; align-items: stretch; }
.t1-conduit { flex: 0 0 22px; display: grid; place-items: center; }
.t1-conduit::before { content: ""; width: 100%; height: 3px; background: var(--tone, var(--line)); }
.t1-meter { height: 14px; background: var(--line); margin-top: 8px; }
.t1-meter > i { display: block; height: 100%; background: var(--tone); }
.t1-phases { display: flex; flex-wrap: wrap; gap: 6px 20px; margin-bottom: 14px; }
.t1-phase { color: var(--mut); }
.t1-phase[data-active="true"] { color: var(--text); font-weight: 700; text-decoration: underline; text-decoration-thickness: 3px; text-underline-offset: .25em; }
.t1-matrix { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 6px; }
.t1-cell { min-height: 44px; display: grid; place-items: center; background: var(--tone, var(--line)); color: var(--bg); font-weight: 600; font-size: 16px; }
.t1-cell[data-ray="true"] { outline: 3px solid var(--text); }
.t1-cell[data-ring="true"] { box-shadow: inset 0 0 0 3px var(--bg), inset 0 0 0 5px var(--tone); }
.t2-wrap svg { display: block; width: 100%; height: auto; max-width: 760px; margin: 0 auto; font-family: var(--sans); }
.t2-wrap svg text { font-size: 14px; }
.t2-foot { font-size: 17px; margin-top: 14px; }
dialog#ir-dialog { width: min(760px, calc(100vw - 24px)); max-height: calc(100dvh - 48px); padding: 0; border: 2px solid var(--text); border-radius: 6px; background: var(--bg); color: var(--text); }
dialog#ir-dialog::backdrop { background: rgba(0, 0, 0, .6); }
.dlg-head { display: flex; align-items: center; justify-content: space-between; padding: 12px 18px; border-bottom: 1px solid var(--line); }
.dlg-pre { margin: 0; padding: 18px; overflow: auto; max-height: calc(100dvh - 140px); font: 15px/1.5 var(--mono); }

@media (max-width: 860px) {
  .hero { padding-block: 16px 0; }
  .foot .wrap { flex-direction: column-reverse; align-items: flex-start; }
  .hero .wrap, .split, .mgrid, .projects { grid-template-columns: minmax(0, 1fr); }
  .hero .wrap { gap: 36px; }
  .mgrid { gap: 32px; padding-top: 24px; }
  .rb { grid-template-columns: 36px 1fr; padding-inline: 8px; }
  .rb .orb { width: 36px; }
  .rail { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .story { padding-block: 52px; }
  .section { padding-top: 52px; }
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
  .t1-layers { grid-template-columns: minmax(0, 1fr); }
  .t1-pipe { flex-direction: column; }
  .t1-conduit { flex-basis: 18px; }
  .t1-conduit::before { width: 3px; height: 100%; }
  .t1-matrix { grid-template-columns: repeat(6, minmax(0, 1fr)); }
}
@media (prefers-reduced-motion: reduce) { html { scroll-behavior: auto; } .art, .art * { animation: none !important; } }
"#;
