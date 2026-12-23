use graph_ir::{NodeShape, Tone, VisualSpec};
use layout_core::{EdgePath, layout_graph};
use leptos::prelude::*;

fn tone_attr(t: Tone) -> &'static str {
    match t {
        Tone::Accent => "accent",
        Tone::Studio => "studio",
        Tone::Bad => "bad",
        Tone::Neutral => "neutral",
    }
}

fn tone_hex(t: Tone) -> &'static str {
    match t {
        Tone::Accent => "var(--accent)",
        Tone::Studio => "var(--studio)",
        Tone::Bad => "var(--bad)",
        Tone::Neutral => "var(--faint)",
    }
}

#[component]
pub fn RenderSpec(spec: VisualSpec, #[prop(default = 640.0)] width: f32) -> impl IntoView {
    match spec {
        VisualSpec::Composite { items, .. } => view! {
            <div style="display:flex;flex-direction:column;gap:8px;min-width:0">
                {items.into_iter().map(|it| view! { <RenderSpec spec=it width=width /> }).collect_view()}
            </div>
        }
        .into_any(),
        VisualSpec::Layers { title, bands, .. } => view! {
            <div class="t1-wrap">
                <div class="t1-head"><span>{title}</span></div>
                <div class="t1-layers">
                    {bands.into_iter().map(|b| view! {
                        <div class="t1-band" data-tone=tone_attr(b.tone)>
                            <strong>{b.label}</strong>
                            <div style="color:var(--mut)">{b.sub}</div>
                        </div>
                    }).collect_view()}
                </div>
            </div>
        }
        .into_any(),
        VisualSpec::Pipeline { title, conduit_tone, steps, .. } => {
            let count = steps.len();
            view! {
                <div class="t1-wrap">
                    <div class="t1-head"><span>{title}</span></div>
                    <div class="t1-pipe">
                        {steps.into_iter().enumerate().map(|(i, s)| {
                            let show_conduit = i + 1 < count;
                            view! {
                                <div class="t1-node" data-step=s.id data-tone=tone_attr(s.tone)>
                                    <div class="t1-node-title">{s.label}</div>
                                    <div class="t1-node-sub">{s.sub}</div>
                                    {s.meter.map(|m| {
                                        let style = format!("width:{}%", (m.clamp(0.0, 1.0) * 100.0).round());
                                        view! { <div class="t1-meter" data-tone=tone_attr(s.tone)><i style=style></i></div> }
                                    })}
                                </div>
                                {if show_conduit {
                                    Some(view! { <div class="t1-conduit" data-tone=tone_attr(conduit_tone) aria-hidden="true"></div> })
                                } else {
                                    None
                                }}
                            }
                        }).collect_view()}
                    </div>
                </div>
            }
            .into_any()
        }
        VisualSpec::Matrix {
            phases,
            active_phase,
            cells,
            caption,
            ..
        } => view! {
            <div class="t1-wrap">
                <div class="t1-phases">
                    {phases.into_iter().enumerate().map(|(i, p)| {
                        let active = if active_phase == Some(i) { "true" } else { "false" };
                        let label = if i > 0 { format!("-> {p}") } else { p };
                        view! { <span class="t1-phase" data-active=active>{label}</span> }
                    }).collect_view()}
                </div>
                <div class="t1-matrix">
                    {cells.into_iter().map(|c| view! {
                        <div class="t1-cell" data-tone=tone_attr(c.tone)>{c.label}</div>
                    }).collect_view()}
                </div>
                <div class="t1-head"><span>{caption}</span></div>
            </div>
        }
        .into_any(),
        g @ VisualSpec::Graph { .. } => match layout_graph(&g, width) {
            Ok(layout) => {
                let vb = format!("0 0 {} {}", layout.width, layout.height);
                let is_splunk_topo = layout.id == "splunk-topo";
                let l1_min_y = layout
                    .nodes
                    .iter()
                    .filter(|n| n.layer == 1)
                    .map(|n| n.rect.y)
                    .fold(f32::MAX, f32::min);
                view! {
                    <div class="t2-wrap">
                        <svg viewBox=vb width=layout.width.to_string() height=layout.height.to_string() role="img" aria-label=layout.footer.clone()>
                            {layout.edges.into_iter().map(|e| {
                                let d = match e.path {
                                    EdgePath::Cubic { p0, c1, c2, p3 } => format!("M {} {} C {} {}, {} {}, {} {}", p0.x, p0.y, c1.x, c1.y, c2.x, c2.y, p3.x, p3.y),
                                    EdgePath::Polyline { points } => points.into_iter().enumerate().map(|(i, p)| if i == 0 { format!("M {} {}", p.x, p.y) } else { format!("L {} {}", p.x, p.y) }).collect::<Vec<_>>().join(" "),
                                };
                                view! {
                                    <path d=d fill="none" stroke=tone_hex(e.tone) stroke-width="1.4" opacity="0.72" />
                                }
                            }).collect_view()}
                            {layout.nodes.into_iter().filter(|n| !n.hidden).map(|n| {
                                let col = tone_hex(n.tone);
                                match n.shape {
                                    NodeShape::Circle => view! {
                                        <circle cx=n.rect.cx().to_string() cy=n.rect.cy().to_string() r=(n.rect.w * 0.4).to_string() fill="none" stroke=col stroke-width="1.4" />
                                    }.into_any(),
                                    NodeShape::Square => view! {
                                        <rect x=n.rect.x.to_string() y=n.rect.y.to_string() width=n.rect.w.to_string() height=n.rect.h.to_string() fill="none" stroke=col stroke-width="1.4" />
                                    }.into_any(),
                                    NodeShape::Box => view! {
                                        <g>
                                            <rect x=n.rect.x.to_string() y=n.rect.y.to_string() width=n.rect.w.to_string() height=n.rect.h.to_string() rx="3" fill="var(--panel)" stroke=col stroke-width="1.4" />
                                            <text x=n.rect.cx().to_string() y=(n.rect.y + 21.0).to_string() text-anchor="middle" font-size="12" font-weight="600" fill="var(--text)" font-family="Consolas, Inconsolata, ui-monospace, monospace">{n.label}</text>
                                            <text x=n.rect.cx().to_string() y=(n.rect.y + 39.0).to_string() text-anchor="middle" font-size="12" fill="var(--mut)" font-family="Consolas, Inconsolata, ui-monospace, monospace">{n.sub}</text>
                                        </g>
                                    }.into_any(),
                                }
                            }).collect_view()}
                            {is_splunk_topo.then(|| view! {
                                <text x="16" y="14" font-size="10" fill="var(--faint)" font-family="Consolas, Inconsolata, ui-monospace, monospace" letter-spacing="0.06em">"SEARCH HEADS · QUERY TIER"</text>
                                <rect x="13" y=(l1_min_y - 21.0).to_string() width="174" height="14" rx="2" fill="var(--panel)" fill-opacity="0.92" />
                                <text x="16" y=(l1_min_y - 10.0).to_string() font-size="10" fill="var(--faint)" font-family="Consolas, Inconsolata, ui-monospace, monospace" letter-spacing="0.06em">"INDEXERS · STORAGE TIER"</text>
                            })}
                        </svg>
                        <div class="t2-foot">{layout.footer}</div>
                    </div>
                }.into_any()
            }
            Err(_) => view! { <div class="t2-wrap">"Invalid graph spec"</div> }.into_any(),
        },
    }
}
