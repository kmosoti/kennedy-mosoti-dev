use crate::{RuntimeCtx, el_by_id, html_by_id};
use graph_ir::Tone;
use layout_core::{EdgePath, GraphLayout, Point, layout_graph};
use web_sys::{Document, Element};

#[derive(Clone)]
pub struct PacketRef {
    pub el: Element,
    pub ack_el: Option<Element>,
    pub path: EdgePath,
    pub active: bool,
    pub bidir: bool,
    pub idx: usize,
}

pub fn tone_var(tone: Tone) -> &'static str {
    match tone {
        Tone::Accent => "var(--accent)",
        Tone::Studio => "var(--studio)",
        Tone::Bad => "var(--bad)",
        Tone::Neutral => "var(--mut)",
    }
}

pub fn tone_attr(tone: Tone) -> &'static str {
    match tone {
        Tone::Accent => "accent",
        Tone::Studio => "studio",
        Tone::Bad => "bad",
        Tone::Neutral => "neutral",
    }
}

pub fn render_graph_svg(
    doc: &Document,
    mount_id: &str,
    spec: &graph_ir::VisualSpec,
) -> Option<(GraphLayout, Vec<PacketRef>)> {
    let mount = el_by_id(doc, mount_id)?;
    let width = (mount.client_width() - 20).max(300) as f32;
    let layout = layout_graph(spec, width).ok()?;

    let ns = "http://www.w3.org/2000/svg";
    let svg = doc.create_element_ns(Some(ns), "svg").ok()?;
    let _ = svg.set_attribute(
        "viewBox",
        &format!("0 0 {} {}", layout.width, layout.height),
    );
    let _ = svg.set_attribute("width", &format!("{}", layout.width));
    let _ = svg.set_attribute("height", &format!("{}", layout.height));
    let _ = svg.set_attribute("role", "img");
    let _ = svg.set_attribute("aria-label", &layout.footer);

    let mut packets = Vec::new();
    for (idx, e) in layout.edges.iter().enumerate() {
        let col = tone_var(e.tone);
        let d = match &e.path {
            EdgePath::Cubic { p0, c1, c2, p3 } => format!(
                "M {} {} C {} {}, {} {}, {} {}",
                p0.x, p0.y, c1.x, c1.y, c2.x, c2.y, p3.x, p3.y
            ),
            EdgePath::Polyline { points } => points
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    if i == 0 {
                        format!("M {} {}", p.x, p.y)
                    } else {
                        format!("L {} {}", p.x, p.y)
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        };
        if let Ok(path) = doc.create_element_ns(Some(ns), "path") {
            let _ = path.set_attribute("d", &d);
            let _ = path.set_attribute("fill", "none");
            let _ = path.set_attribute("stroke", col);
            let _ = path.set_attribute("stroke-width", "1.5");
            let _ = path.set_attribute("opacity", "0.78");
            if e.dashed {
                let _ = path.set_attribute("stroke-dasharray", "5 5");
            }
            let _ = svg.append_child(&path);
        }
        if let Ok(pkt) = doc.create_element_ns(Some(ns), "circle") {
            let p0 = sample_path(&e.path, 0.0);
            let _ = pkt.set_attribute("cx", &format!("{:.1}", p0.x));
            let _ = pkt.set_attribute("cy", &format!("{:.1}", p0.y));
            let _ = pkt.set_attribute("r", "3.4");
            let _ = pkt.set_attribute("fill", col);
            let _ = pkt.set_attribute("opacity", if e.active { "1" } else { "0" });
            let _ = svg.append_child(&pkt);
            let ack_el = if e.bidir {
                let p1 = sample_path(&e.path, 1.0);
                doc.create_element_ns(Some(ns), "circle").ok().inspect(|a| {
                    let _ = a.set_attribute("cx", &format!("{:.1}", p1.x));
                    let _ = a.set_attribute("cy", &format!("{:.1}", p1.y));
                    let _ = a.set_attribute("r", "2.6");
                    let _ = a.set_attribute("fill", "var(--mut)");
                    let _ = a.set_attribute("opacity", "0.7");
                    let _ = svg.append_child(a);
                })
            } else {
                None
            };
            packets.push(PacketRef {
                el: pkt,
                ack_el,
                path: e.path.clone(),
                active: e.active,
                bidir: e.bidir,
                idx,
            });
        }
        if let Some(lbl) = &e.label {
            let tw = lbl.len() as f32 * 7.2 + 12.0;
            if let Ok(bg) = doc.create_element_ns(Some(ns), "rect") {
                let _ = bg.set_attribute("x", &format!("{}", e.label_pos.x - tw * 0.5));
                let _ = bg.set_attribute("y", &format!("{}", e.label_pos.y - 10.0));
                let _ = bg.set_attribute("width", &format!("{tw}"));
                let _ = bg.set_attribute("height", "18");
                let _ = bg.set_attribute("rx", "9");
                let _ = bg.set_attribute("fill", "var(--panel)");
                let _ = bg.set_attribute("stroke", col);
                let _ = svg.append_child(&bg);
            }
            if let Ok(txt) = doc.create_element_ns(Some(ns), "text") {
                let _ = txt.set_attribute("x", &format!("{}", e.label_pos.x));
                let _ = txt.set_attribute("y", &format!("{}", e.label_pos.y + 3.5));
                let _ = txt.set_attribute("text-anchor", "middle");
                let _ = txt.set_attribute("font-size", "12");
                let _ = txt.set_attribute("fill", col);
                txt.set_text_content(Some(lbl));
                let _ = svg.append_child(&txt);
            }
        }
    }

    for n in &layout.nodes {
        if n.hidden {
            continue;
        }
        let col = tone_var(n.tone);
        match n.shape {
            graph_ir::NodeShape::Circle => {
                if let Ok(c) = doc.create_element_ns(Some(ns), "circle") {
                    let _ = c.set_attribute("cx", &format!("{}", n.rect.cx()));
                    let _ = c.set_attribute("cy", &format!("{}", n.rect.cy()));
                    let _ = c.set_attribute("r", &format!("{}", n.rect.w * 0.4));
                    let _ = c.set_attribute("stroke", col);
                    let _ = c.set_attribute("stroke-width", "1.4");
                    let _ =
                        c.set_attribute("fill", if n.tone == Tone::Accent { col } else { "none" });
                    if n.tone == Tone::Accent {
                        let _ = c.set_attribute("fill-opacity", "0.35");
                    }
                    let _ = svg.append_child(&c);
                }
            }
            graph_ir::NodeShape::Square => {
                if let Ok(r) = doc.create_element_ns(Some(ns), "rect") {
                    let s = n.rect.w * 0.78;
                    let _ = r.set_attribute("x", &format!("{}", n.rect.cx() - s * 0.5));
                    let _ = r.set_attribute("y", &format!("{}", n.rect.cy() - s * 0.5));
                    let _ = r.set_attribute("width", &format!("{s}"));
                    let _ = r.set_attribute("height", &format!("{s}"));
                    let _ = r.set_attribute("rx", "2");
                    let _ = r.set_attribute("stroke", col);
                    let _ = r.set_attribute("stroke-width", "1.4");
                    let _ =
                        r.set_attribute("fill", if n.tone == Tone::Accent { col } else { "none" });
                    if n.tone == Tone::Accent {
                        let _ = r.set_attribute("fill-opacity", "0.35");
                    }
                    let _ = svg.append_child(&r);
                }
            }
            graph_ir::NodeShape::Box => {
                if let Ok(g) = doc.create_element_ns(Some(ns), "g") {
                    if let Ok(r) = doc.create_element_ns(Some(ns), "rect") {
                        let _ = r.set_attribute("x", &format!("{}", n.rect.x));
                        let _ = r.set_attribute("y", &format!("{}", n.rect.y));
                        let _ = r.set_attribute("width", &format!("{}", n.rect.w));
                        let _ = r.set_attribute("height", &format!("{}", n.rect.h));
                        let _ = r.set_attribute("rx", "3");
                        let _ = r.set_attribute("fill", "var(--bg)");
                        let _ = r.set_attribute("stroke", col);
                        let _ = r.set_attribute("stroke-width", "1.4");
                        let _ = g.append_child(&r);
                    }
                    if let Some(m) = n.meter
                        && m > 0.0
                        && let Ok(mb) = doc.create_element_ns(Some(ns), "rect")
                    {
                        let fh = m.clamp(0.0, 1.0) * (n.rect.h - 4.0);
                        let _ = mb.set_attribute("x", &format!("{}", n.rect.x + 2.0));
                        let _ =
                            mb.set_attribute("y", &format!("{}", n.rect.y + n.rect.h - 2.0 - fh));
                        let _ =
                            mb.set_attribute("width", &format!("{}", (n.rect.w - 4.0).max(0.0)));
                        let _ = mb.set_attribute("height", &format!("{fh}"));
                        let _ = mb.set_attribute("fill", "var(--studio)");
                        let _ = mb.set_attribute("opacity", "0.36");
                        let _ = g.append_child(&mb);
                    }
                    if let Ok(t1) = doc.create_element_ns(Some(ns), "text") {
                        let _ = t1.set_attribute("x", &format!("{}", n.rect.cx()));
                        let _ = t1.set_attribute("y", &format!("{}", n.rect.y + 21.0));
                        let _ = t1.set_attribute("text-anchor", "middle");
                        let _ = t1.set_attribute("font-size", "12");
                        let _ = t1.set_attribute("font-weight", "600");
                        let _ = t1.set_attribute("fill", "var(--text)");
                        t1.set_text_content(Some(&n.label));
                        let _ = g.append_child(&t1);
                    }
                    if let Ok(t2) = doc.create_element_ns(Some(ns), "text") {
                        let _ = t2.set_attribute("x", &format!("{}", n.rect.cx()));
                        let _ = t2.set_attribute("y", &format!("{}", n.rect.y + 39.0));
                        let _ = t2.set_attribute("text-anchor", "middle");
                        let _ = t2.set_attribute("font-size", "12");
                        let _ = t2.set_attribute(
                            "fill",
                            if n.tone == Tone::Bad {
                                "var(--bad)"
                            } else if n.tone == Tone::Studio {
                                "var(--text)"
                            } else {
                                "var(--mut)"
                            },
                        );
                        t2.set_text_content(Some(&n.sub));
                        let _ = g.append_child(&t2);
                    }
                    let _ = svg.append_child(&g);
                }
            }
        }
    }

    mount.set_inner_html("");
    if let Ok(wrap) = doc.create_element("div") {
        wrap.set_class_name("t2-wrap");
        let _ = wrap.append_child(&svg);
        if let Ok(foot) = doc.create_element("div") {
            foot.set_class_name("t2-foot");
            foot.set_text_content(Some(&layout.footer));
            let _ = wrap.append_child(&foot);
        }
        let _ = mount.append_child(&wrap);
    }

    Some((layout, packets))
}

pub fn animate_packets(packets: &[PacketRef], t_sec: f64) {
    for p in packets {
        if !p.active {
            continue;
        }
        let f = ((t_sec * 0.68 + p.idx as f64 * 0.23) % 1.0) as f32;
        let pt = sample_path(&p.path, f);
        let _ = p.el.set_attribute("cx", &format!("{:.1}", pt.x));
        let _ = p.el.set_attribute("cy", &format!("{:.1}", pt.y));
        if let Some(ack) = &p.ack_el
            && p.bidir
        {
            let apt = sample_path(&p.path, 1.0 - f);
            let _ = ack.set_attribute("cx", &format!("{:.1}", apt.x));
            let _ = ack.set_attribute("cy", &format!("{:.1}", apt.y));
        }
    }
}

fn sample_path(path: &EdgePath, t: f32) -> Point {
    match path {
        EdgePath::Cubic { p0, c1, c2, p3 } => {
            let mt = 1.0 - t;
            Point {
                x: mt * mt * mt * p0.x
                    + 3.0 * mt * mt * t * c1.x
                    + 3.0 * mt * t * t * c2.x
                    + t * t * t * p3.x,
                y: mt * mt * mt * p0.y
                    + 3.0 * mt * mt * t * c1.y
                    + 3.0 * mt * t * t * c2.y
                    + t * t * t * p3.y,
            }
        }
        EdgePath::Polyline { points } if points.len() >= 2 => {
            let segs = points.len() - 1;
            let scaled = (t * segs as f32).clamp(0.0, segs as f32 - 0.0001);
            let i = scaled as usize;
            let u = scaled - i as f32;
            Point {
                x: points[i].x + (points[i + 1].x - points[i].x) * u,
                y: points[i].y + (points[i + 1].y - points[i].y) * u,
            }
        }
        EdgePath::Polyline { points } => {
            points.first().copied().unwrap_or(Point { x: 0.0, y: 0.0 })
        }
    }
}

pub fn render_tier1_html(spec: &graph_ir::VisualSpec) -> String {
    match spec {
        graph_ir::VisualSpec::Composite { items, .. } => items
            .iter()
            .map(render_tier1_html)
            .collect::<Vec<_>>()
            .join(""),
        graph_ir::VisualSpec::Layers { title, bands, .. } => {
            let cols = bands
                .iter()
                .map(|b| format!("{}fr", b.weight))
                .collect::<Vec<_>>()
                .join(" ");
            let body = bands
                .iter()
                .map(|b| {
                    format!(
                        "<div class=\"t1-band\" data-tone=\"{}\"><strong>{}</strong><span>{}</span></div>",
                        tone_attr(b.tone),
                        esc(&b.label),
                        esc(&b.sub)
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            format!(
                "<div class=\"t1-wrap\"><div class=\"t1-head\"><span>{}</span></div><div class=\"t1-layers\" style=\"--layer-cols:{cols}\">{body}</div></div>",
                esc(title)
            )
        }
        graph_ir::VisualSpec::Pipeline {
            title,
            conduit_tone,
            steps,
            ..
        } => {
            let mut parts = Vec::new();
            for (i, s) in steps.iter().enumerate() {
                let meter = s.meter.map(|m| {
                    let pct = (m.clamp(0.0, 1.0) * 100.0).round();
                    format!(
                        "<div class=\"t1-meter\" data-tone=\"{}\"><i style=\"width:{pct}%\"></i></div>",
                        tone_attr(s.tone)
                    )
                }).unwrap_or_default();
                parts.push(format!(
                    "<div class=\"t1-node\" data-step=\"{}\" data-tone=\"{}\" data-pulse=\"{}\"><div class=\"t1-node-title\">{}</div><div class=\"t1-node-sub\">{}</div>{meter}</div>",
                    esc(&s.id),
                    tone_attr(s.tone),
                    s.pulse,
                    esc(&s.label),
                    esc(&s.sub)
                ));
                if i + 1 < steps.len() {
                    parts.push(format!(
                        "<div class=\"t1-conduit\" data-tone=\"{}\" aria-hidden=\"true\"></div>",
                        tone_attr(*conduit_tone)
                    ));
                }
            }
            format!(
                "<div class=\"t1-wrap\"><div class=\"t1-head\"><span>{}</span></div><div class=\"t1-pipe\">{}</div></div>",
                esc(title),
                parts.join("")
            )
        }
        graph_ir::VisualSpec::Matrix {
            phases,
            active_phase,
            cells,
            caption,
            ..
        } => {
            let ph = phases
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    format!(
                        "<span class=\"t1-phase\" data-active=\"{}\">{}</span>",
                        *active_phase == Some(i),
                        esc(p)
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            let grid = cells
                .iter()
                .map(|c| {
                    format!(
                        "<div class=\"t1-cell\" data-tone=\"{}\" data-jitter=\"{}\" data-ray=\"{}\" data-ring=\"{}\">{}</div>",
                        tone_attr(c.tone),
                        c.jitter,
                        c.ray,
                        c.ring,
                        esc(&c.label)
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            format!(
                "<div class=\"t1-wrap\"><div class=\"t1-phases\">{ph}</div><div class=\"t1-matrix\">{grid}</div><div class=\"t1-head\"><span>{}</span></div></div>",
                esc(caption)
            )
        }
        graph_ir::VisualSpec::Graph { .. } => String::new(),
    }
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn scroll_log_bottom(ctx: &RuntimeCtx, id: &str) {
    if let Some(el) = html_by_id(&ctx.doc, id) {
        el.set_scroll_top(el.scroll_height());
    }
}
