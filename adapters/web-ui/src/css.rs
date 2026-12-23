pub const SITE_CSS: &str = r#"
@font-face {
  font-family: 'Inconsolata';
  font-weight: 400 700;
  font-style: normal;
  font-display: swap;
  src: url('/fonts/inconsolata.woff2') format('woff2');
}
:root { color-scheme: light dark; }
#shell[data-theme="dark"] {
  --bg: #07080a; --panel: #0e1015; --glass: rgba(255,255,255,.04);
  --hair: rgba(255,255,255,.09); --hair2: rgba(255,255,255,.2);
  --text: #f3f2ee; --mut: #9b9ea6; --faint: #7c8291;
  --accent: #5eead4; --asoft: rgba(94,234,212,.12);
  --studio: #fbbf24; --ssoft: rgba(251,191,36,.13);
  --bad: #f87171; --bsoft: rgba(248,113,113,.13);
  --mono: 'Consolas', 'Inconsolata', ui-monospace, monospace;
  --sans: system-ui, -apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
  --serif: var(--sans);
}
#shell[data-theme="light"] {
  --bg: #f7f5f0; --panel: #eeebe4; --glass: rgba(17,19,24,.035);
  --hair: rgba(17,19,24,.1); --hair2: rgba(17,19,24,.22);
  --text: #141518; --mut: #4c505b; --faint: #636875;
  --accent: #0f766e; --asoft: rgba(15,118,110,.1);
  --studio: #b45309; --ssoft: rgba(180,83,9,.11);
  --bad: #dc2626; --bsoft: rgba(220,38,38,.1);
  --mono: 'Consolas', 'Inconsolata', ui-monospace, monospace;
  --sans: system-ui, -apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
  --serif: var(--sans);
}
#shell {
  --hud: var(--accent); --hsoft: var(--asoft);
  position: relative; min-height: 100dvh; background: var(--bg); color: var(--text);
  font: 14px/1.6 var(--mono); -webkit-font-smoothing: antialiased; overflow-x: hidden;
}
#shell[data-site="moiric"] { --hud: var(--studio); --hsoft: var(--ssoft); }
*, *::before, *::after { box-sizing: border-box; }
html, body { margin: 0; padding: 0; overflow-x: hidden; }
a { color: inherit; text-decoration: none; }
button, input { font-family: inherit; }
:where(a:any-link, button, input, [tabindex="0"]):focus-visible { outline: 2px solid var(--hud); outline-offset: 2px; }
.grid-bg, .scan { position: fixed; inset: 0; pointer-events: none; }
.grid-bg {
  z-index: 0; opacity: .35;
  background: radial-gradient(ellipse 60% 40% at 15% 0, color-mix(in srgb, var(--hud) 14%, transparent), transparent 70%),
    linear-gradient(var(--hair) 1px, transparent 1px) 0 0 / 48px 48px,
    linear-gradient(90deg, var(--hair) 1px, transparent 1px) 0 0 / 48px 48px;
}
.scan { z-index: 2; overflow: hidden; background: repeating-linear-gradient(0deg, color-mix(in srgb, var(--hud) 3%, transparent) 0 1px, transparent 1px 3px); }
.scan::after {
  content: ""; position: absolute; left: 0; right: 0; top: -160px; height: 160px;
  background: linear-gradient(transparent, color-mix(in srgb, var(--hud) 8%, transparent), transparent);
  animation: sw 9s linear infinite;
}
@keyframes sw { to { transform: translateY(calc(100vh + 320px)); } }
.navw { position: fixed; top: 8px; left: 0; right: 0; z-index: 40; display: flex; justify-content: center; padding: 0 8px; pointer-events: none; }
.nav {
  pointer-events: auto; display: inline-flex; align-items: center; gap: 3px; max-width: calc(100vw - 16px);
  overflow-x: auto; scrollbar-width: none; padding: 4px 6px; border-radius: 999px;
  background: color-mix(in srgb, var(--bg) 82%, transparent); backdrop-filter: blur(18px);
  box-shadow: 0 8px 32px rgba(0,0,0,.22), inset 0 0 0 1px var(--hair);
}
.np { border: 0; background: 0; font: 12px var(--mono); color: var(--mut); min-height: 28px; padding: 4px 11px; border-radius: 999px; white-space: nowrap; cursor: pointer; display: inline-flex; align-items: center; }
.np.on { background: var(--hsoft); color: var(--hud); font-weight: 600; box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--hud) 45%, transparent); }
.sep { width: 1px; height: 16px; background: var(--hair); margin: 0 2px; flex: none; }
.k { position: relative; z-index: 1; max-width: 1220px; width: 100%; margin: 0 auto; padding: 56px 16px 32px; }
.eyebrow { font: 12px var(--mono); letter-spacing: .06em; text-transform: uppercase; color: var(--hud); margin: 0 0 8px; }
.orb, .led { display: inline-block; width: 7px; height: 7px; border-radius: 50%; background: var(--hud); box-shadow: 0 0 12px var(--hud); animation: pl 1.8s ease-in-out infinite; vertical-align: middle; margin-right: 7px; }
@keyframes pl { 50% { opacity: .3; } }
#shell h1 { font: 600 clamp(28px, 4.2vw, 44px)/1.12 var(--mono); letter-spacing: -.03em; margin: 0 0 10px; max-width: 24ch; }
#shell h1 em { font-style: italic; color: var(--hud); text-shadow: 0 0 28px color-mix(in srgb, var(--hud) 40%, transparent); }
.lead { color: var(--mut); max-width: 62ch; margin: 0 0 14px; font: 15px/1.62 var(--sans); }
.glance { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; margin: 14px 0; }
@media (max-width: 680px) { .glance { grid-template-columns: minmax(0, 1fr); } }
.gcard { border: 1px solid var(--hair); background: var(--glass); padding: 9px 11px; min-width: 0; }
.gcard-lbl { display: block; font: 11px var(--mono); text-transform: uppercase; letter-spacing: .05em; color: var(--hud); margin-bottom: 2px; }
.gcard-val { display: block; font: 13.5px/1.4 var(--sans); color: var(--text); }
.acts { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; }
.ghost { border: 1px solid var(--hair); background: var(--glass); color: var(--text); font: 12px var(--mono); min-height: 30px; padding: 5px 12px; border-radius: 999px; cursor: pointer; display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; }
.ghost:hover, .ghost[aria-pressed="true"] { background: var(--hsoft); color: var(--hud); border-color: color-mix(in srgb, var(--hud) 45%, transparent); }
.tl { border-bottom: 1px solid var(--hair2); font: 13px var(--mono); }
.tl:hover { color: var(--hud); border-color: var(--hud); }
.hero { display: grid; grid-template-columns: minmax(0,1fr) minmax(0,1.05fr); gap: 22px; align-items: stretch; }
@media (max-width: 880px) { .hero { grid-template-columns: minmax(0,1fr); gap: 16px; } }
/* Interactive Rust/WASM Systems Terminal */
.term {
  border: 1px solid var(--hair2); background: color-mix(in srgb, var(--panel) 92%, transparent);
  display: flex; flex-direction: column; min-width: 0; font: 12px/1.55 var(--mono);
  box-shadow: 0 0 36px color-mix(in srgb, var(--hud) 10%, transparent);
}
.term-top { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 6px; padding: 8px 12px; border-bottom: 1px solid var(--hair); color: var(--hud); }
.term-log { padding: 10px 12px; height: 224px; overflow-y: auto; display: flex; flex-direction: column; gap: 4px; color: var(--mut); }
.tline { word-break: break-word; }
.tline.cmd { color: var(--text); }
.tline.ok { color: var(--accent); }
.tline.warn { color: var(--studio); }
.tline.out { color: var(--mut); }
.term-chips { display: flex; flex-wrap: wrap; gap: 5px; padding: 6px 12px; border-top: 1px solid var(--hair); }
.term-chip { border: 1px solid var(--hair); background: var(--glass); color: var(--mut); font: 12px var(--mono); padding: 3px 9px; border-radius: 999px; cursor: pointer; min-height: 26px; }
.term-chip:hover { border-color: var(--hud); color: var(--hud); background: var(--hsoft); }
.term-form { display: flex; align-items: center; gap: 8px; padding: 8px 12px; border-top: 1px solid var(--hair); background: var(--bg); }
.term-prompt { color: var(--hud); white-space: nowrap; }
.term-input { flex: 1 1 0; min-width: 0; border: 0; background: transparent; color: var(--text); font: 12px var(--mono); padding: 4px 0; }
.term-input:focus { outline: none; }
.term-cursor { display: inline-block; width: 7px; height: 14px; background: var(--hud); animation: blink 1.1s steps(1) infinite; vertical-align: middle; }
@keyframes blink { 50% { opacity: 0; } }
/* Fleet Matrix */
.fleet { margin: 24px 0 0; }
.viz-head { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: baseline; gap: 6px 14px; margin: 0 0 4px; }
.viz-title { font: 600 14px var(--mono); color: var(--text); }
.fs { font: 12px var(--mono); letter-spacing: .04em; text-transform: uppercase; color: var(--hud); margin: 0; }
.legend { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 16px; margin: 0 0 10px; font: 12px var(--mono); color: var(--faint); }
.legend span { display: inline-flex; align-items: center; gap: 6px; }
.legend i { display: inline-block; width: 8px; height: 8px; border-radius: 1px; }
.legend i.lg-wait { background: var(--hair2); }
.legend i.lg-canary { background: var(--studio); }
.legend i.lg-done { background: var(--accent); }
#fleet { display: block; width: 100%; }
.cap { font: 14.5px/1.62 var(--sans); color: var(--mut); max-width: 68ch; margin: 10px 0 0; }
.cap strong { color: var(--text); }
.bound { font: 12px var(--mono); color: var(--faint); margin: 6px 0 0; }
.ev-tag { font: 12px var(--mono); padding: 1px 7px; border-radius: 999px; border: 1px solid var(--hair2); color: var(--hud); background: var(--hsoft); margin-left: 4px; }
.ir-badge { display: inline-flex; align-items: center; gap: 5px; font: 12px var(--mono); color: var(--faint); border: 1px solid var(--hair); background: var(--glass); border-radius: 999px; padding: 2px 9px; }
.ins { display: grid; grid-template-columns: minmax(0,1fr) minmax(0,1.15fr); gap: 24px; align-items: center; margin-top: 32px; padding-top: 24px; border-top: 1px solid var(--hair); }
.ins.rev { grid-template-columns: minmax(0,1.15fr) minmax(0,1fr); }
.ins.rev .iv { order: -1; }
@media (max-width: 860px) { .ins, .ins.rev { grid-template-columns: minmax(0,1fr); gap: 14px; } .ins.rev .iv { order: 0; } }
.big { font: 600 clamp(24px, 3.4vw, 36px)/1.08 var(--mono); color: var(--hud); text-shadow: 0 0 24px color-mix(in srgb, var(--hud) 34%, transparent); }
.ins h2 { font-size: 17px; margin: 6px 0; }
.ins p { color: var(--mut); font: 14.5px/1.62 var(--sans); max-width: 62ch; margin: 0 0 8px; }
.pfr { display: grid; grid-template-columns: 74px minmax(0, 1fr); gap: 7px 12px; margin: 10px 0 12px; max-width: 62ch; }
.pfr dt { font: 600 11px/1.8 var(--mono); text-transform: uppercase; letter-spacing: .05em; color: var(--hud); margin: 0; }
.pfr dt.pfr-prob { color: var(--studio); }
.pfr dt.pfr-res { color: var(--text); }
.pfr dd { font: 14.5px/1.55 var(--sans); color: var(--mut); margin: 0; }
.tx-row { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; margin: 4px 0; }
.tx-lbl { font: 12px var(--mono); color: var(--mut); min-width: 112px; }
.tx { line-height: 1; margin: 0; }
.tx i { display: inline-block; width: 7px; height: 7px; margin: 1px; border-radius: 50%; background: var(--accent); opacity: .75; }
.tx i.b { background: var(--bad); opacity: 1; }
.cue { font: 12px var(--mono); color: var(--faint); }
.ev-sub { font: 13px/1.45 var(--sans); color: var(--faint); margin: 0 0 6px; }
.lb { font: 12px var(--mono); color: var(--faint); text-transform: uppercase; letter-spacing: .04em; }
.vt { margin: 4px 0 8px; }
.vt i { display: inline-block; width: 9px; height: 14px; margin: 0 3px 3px 0; background: var(--hair2); animation: lit 5s infinite; animation-delay: calc(var(--i) * .12s); }
@keyframes lit { 0%, 8% { background: var(--hair2); } 14%, 90% { background: var(--accent); } 100% { background: var(--hair2); } }
.evb { height: 2px; background: var(--hair2); margin: 6px 0 8px; }
.evb i { display: block; height: 100%; background: var(--hud); box-shadow: 0 0 10px var(--hud); }
#ev { margin: 0; font: 12px/1.6 var(--mono); color: var(--mut); min-height: 9.8em; overflow-x: auto; white-space: pre; }
#ev .d { color: var(--studio); }
/* Layout components */
.t1-wrap, .t2-wrap { border: 1px solid var(--hair); background: color-mix(in srgb, var(--panel) 80%, transparent); padding: 12px; min-width: 0; }
.t1-head { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 6px; font: 12px var(--mono); color: var(--mut); margin-bottom: 8px; }
.t1-layers { display: grid; grid-template-columns: var(--layer-cols, 1fr 1.4fr 1fr); gap: 8px; }
@media (max-width: 620px) { .t1-layers { grid-template-columns: minmax(0,1fr); } }
.t1-band, .t1-node { flex: 1 1 0; min-width: 0; border: 1px solid var(--hair2); background: var(--glass); padding: 10px; font: 12px var(--mono); display: flex; flex-direction: column; gap: 3px; overflow-wrap: anywhere; }
.t1-band[data-tone="accent"], .t1-node[data-tone="accent"] { border-color: var(--accent); background: var(--asoft); }
.t1-band[data-tone="studio"], .t1-node[data-tone="studio"] { border-color: var(--studio); background: var(--ssoft); }
.t1-band[data-tone="bad"], .t1-node[data-tone="bad"] { border-color: var(--bad); background: var(--bsoft); }
.t1-node[data-pulse="true"] { box-shadow: 0 0 18px color-mix(in srgb, var(--accent) 40%, transparent); }
.t1-node-title { font-weight: 600; color: var(--text); }
.t1-node-sub { color: var(--mut); }
.t1-pipe { display: flex; flex-direction: row; align-items: stretch; min-width: 0; }
.t1-conduit { flex: 0 0 24px; position: relative; }
.t1-conduit::before {
  content: ""; position: absolute; left: 0; right: 0; top: 50%; height: 2px; transform: translateY(-50%);
  background: repeating-linear-gradient(90deg, var(--accent) 0 6px, transparent 6px 12px);
  background-size: 24px 2px; animation: flow-x 1.1s linear infinite;
}
.t1-conduit[data-tone="studio"]::before { background: repeating-linear-gradient(90deg, var(--studio) 0 6px, transparent 6px 12px); background-size: 24px 2px; }
.t1-conduit[data-tone="bad"]::before { background: repeating-linear-gradient(90deg, var(--bad) 0 4px, transparent 4px 10px); animation: none; }
@keyframes flow-x { from { background-position: 0 0; } to { background-position: 24px 0; } }
@keyframes flow-y { from { background-position: 0 0; } to { background-position: 0 24px; } }
@media (max-width: 620px) {
  .t1-pipe { flex-direction: column; }
  .t1-conduit { flex: 0 0 20px; width: 100%; }
  .t1-conduit::before { left: 50%; right: auto; top: 0; bottom: 0; width: 2px; height: auto; transform: translateX(-50%); background: repeating-linear-gradient(180deg, var(--accent) 0 6px, transparent 6px 12px); background-size: 2px 24px; animation: flow-y 1.1s linear infinite; }
}
.t1-meter { height: 10px; border: 1px solid var(--hair2); background: var(--bg); overflow: hidden; margin-top: 2px; }
.t1-meter > i { display: block; height: 100%; background: var(--studio); }
.t1-meter[data-tone="accent"] > i { background: var(--accent); }
.t1-meter[data-tone="bad"] > i { background: var(--bad); }
.t1-phases { display: flex; flex-wrap: wrap; gap: 6px; font: 12px var(--mono); margin-bottom: 8px; }
.t1-phase { padding: 2px 8px; border: 1px solid var(--hair); color: var(--faint); }
.t1-phase[data-active="true"] { border-color: var(--studio); color: var(--studio); background: var(--ssoft); font-weight: 600; }
.t1-matrix { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: 7px; margin-bottom: 8px; }
@media (max-width: 520px) { .t1-matrix { grid-template-columns: repeat(4, minmax(0, 1fr)); } }
.t1-cell { position: relative; min-height: 42px; border: 1px solid color-mix(in srgb, var(--accent) 65%, transparent); background: var(--asoft); display: flex; align-items: center; justify-content: center; font: 12px var(--mono); }
.t1-cell[data-tone="studio"] { border-color: var(--studio); background: rgba(251,191,36,.28); }
.t1-cell[data-jitter="true"] { animation: jtr .18s infinite alternate; }
@keyframes jtr { from { transform: translateX(-1px); } to { transform: translateX(1px); } }
.t1-cell[data-ray="true"] { box-shadow: 0 0 12px color-mix(in srgb, var(--studio) 65%, transparent); }
.t1-cell[data-ring="true"]::after { content: ""; position: absolute; inset: 4px; border: 1.5px solid var(--text); border-radius: 50%; opacity: .8; pointer-events: none; }
.t2-wrap svg { display: block; width: 100%; height: auto; max-width: 100%; }
.t2-foot { font: 12px var(--mono); color: var(--faint); text-align: center; margin-top: 8px; padding-top: 6px; border-top: 1px solid var(--hair); overflow-wrap: anywhere; }
/* Trajectory & Independent List */
.sh { font: 12px var(--mono); text-transform: uppercase; letter-spacing: .09em; color: var(--faint); margin: 32px 0 14px; padding-top: 20px; border-top: 1px solid var(--hair); }
.sh::before { content: "▸ "; color: var(--hud); }
.traj { position: relative; padding-left: 34px; }
.traj::before { content: ""; position: absolute; left: 7px; top: 0; bottom: 0; width: 1px; background: var(--hair2); }
.tf { position: absolute; left: 7px; top: 0; width: 2px; margin-left: -.5px; height: calc(var(--p, 0) * 100%); background: var(--hud); box-shadow: 0 0 12px var(--hud); }
.td { position: absolute; left: 7px; top: calc(var(--p, 0) * 100%); width: 11px; height: 11px; margin: -5px 0 0 -5px; border-radius: 50%; background: var(--hud); box-shadow: 0 0 18px var(--hud); }
.wp { position: relative; padding-bottom: 16px; }
.wp::before { content: ""; position: absolute; left: -31px; top: .45em; width: 9px; height: 9px; border-radius: 50%; background: var(--bg); border: 1px solid var(--faint); transition: .35s; }
.wp.on::before { border-color: var(--hud); background: var(--hud); box-shadow: 0 0 12px var(--hud); }
.wd { font: 12px var(--mono); color: var(--hud); }
.wt { font-size: 15.5px; font-weight: 600; }
.wp p { margin: 3px 0 0; color: var(--mut); font: 14.5px/1.58 var(--sans); max-width: 62ch; }
.ind { display: grid; grid-template-columns: 150px minmax(0,1fr); gap: 10px 18px; align-items: baseline; font-size: 14px; color: var(--mut); }
.ind b { font: 600 17px var(--mono); color: var(--text); }
.proj-desc { display: block; font: 14.5px/1.55 var(--sans); color: var(--text); margin: 0; max-width: 62ch; }
.proj-sub { display: block; font: 12px var(--mono); color: var(--faint); margin-top: 2px; }
.certs { display: flex; flex-wrap: wrap; gap: 6px; }
@media (max-width: 640px) { .ind { grid-template-columns: minmax(0,1fr); gap: 2px; } }
/* MOIRIC 3-column console */
.m { position: relative; z-index: 1; min-height: 100dvh; padding-top: 52px; display: grid; grid-template-columns: 196px minmax(0,1fr) 288px; grid-template-rows: auto 1fr; }
.mtop { grid-column: 1 / -1; padding: 12px 18px; border-bottom: 1px solid var(--hair); display: flex; flex-wrap: wrap; gap: 10px 24px; align-items: center; justify-content: space-between; }
.mtop h1 { font-size: clamp(24px, 3.2vw, 34px); margin: 0; max-width: none; }
.inv { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; font: 12px var(--mono); text-transform: uppercase; color: var(--mut); }
.rail { border-right: 1px solid var(--hair); padding: 8px 0; display: flex; flex-direction: column; }
.rb { display: block; width: 100%; text-align: left; border: 0; border-left: 2px solid var(--hair2); background: 0; color: var(--mut); min-height: 48px; padding: 8px 14px; cursor: pointer; font: 600 13px var(--mono); }
.rb small { display: block; font-weight: 400; font-size: 12px; color: var(--faint); }
.rb[aria-selected="true"] { border-color: var(--studio); color: var(--studio); background: linear-gradient(90deg, var(--ssoft), transparent); }
.stage { padding: 14px 18px; min-width: 0; display: flex; flex-direction: column; gap: 8px; }
.stage-head { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 8px 12px; }
.stage h2 { font: 600 24px/1.15 var(--mono); margin: 0; }
.ms { font: 12px var(--mono); color: var(--studio); text-transform: uppercase; letter-spacing: .06em; }
.mstatus { font: 12px var(--mono); padding: 2px 9px; border-radius: 999px; border: 1px solid color-mix(in srgb, var(--studio) 45%, transparent); background: var(--ssoft); color: var(--studio); }
.mstatus.alpha { border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: var(--asoft); color: var(--accent); }
.ctl { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
#md { color: var(--mut); font: 14.5px/1.6 var(--sans); max-width: 64ch; margin: 0; }
.mintro { font: 14.5px/1.55 var(--sans); color: var(--mut); max-width: 64ch; margin: 6px 0 0; }
.inv2 { font: 12px var(--mono); color: var(--studio); margin: 0; }
.mbound { font: 12px var(--mono); color: var(--faint); margin: 0; max-width: 78ch; }
.ledger { border-left: 1px solid var(--hair); padding: 14px; min-width: 0; }
.lh { font: 12px var(--mono); letter-spacing: .08em; text-transform: uppercase; color: var(--faint); margin-bottom: 8px; display: flex; align-items: center; justify-content: space-between; }
#led { font: 12px/1.55 var(--mono); color: var(--mut); max-height: 520px; overflow-x: auto; font-variant-numeric: tabular-nums; }
#led b { color: var(--hud); font-weight: 500; }
#led s { text-decoration: none; color: var(--faint); }
@media (max-width: 960px) {
  .m { display: block; padding-top: 52px; }
  .rail { flex-direction: row; overflow-x: auto; border-right: 0; border-bottom: 1px solid var(--hair); padding: 0; }
  .rb { border-left: 0; border-bottom: 2px solid var(--hair2); white-space: nowrap; width: auto; flex: none; }
  .ledger { border-left: 0; border-top: 1px solid var(--hair); }
}
dialog#ir-dialog { width: min(760px, calc(100vw - 24px)); max-height: calc(100dvh - 48px); padding: 0; border: 1px solid var(--hair2); background: var(--panel); color: var(--text); font: 12px/1.5 var(--mono); }
dialog#ir-dialog::backdrop { background: rgba(0,0,0,.62); backdrop-filter: blur(4px); }
.dlg-head { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; border-bottom: 1px solid var(--hair); }
.dlg-pre { margin: 0; padding: 14px; overflow: auto; max-height: calc(100dvh - 120px); white-space: pre-wrap; color: var(--mut); }
.foot { margin-top: 28px; padding-top: 14px; border-top: 1px solid var(--hair); font: 12px var(--mono); color: var(--faint); display: flex; justify-content: space-between; flex-wrap: wrap; gap: 8px; }
@media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation: none !important; } }
"#;
