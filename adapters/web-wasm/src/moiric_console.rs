use crate::dom_render::{animate_packets, esc, render_graph_svg, render_tier1_html};
use crate::{RuntimeCtx, el_by_id, trace};
use sim_kernel::{CoreInput, EffectCommand, LedgerEntry, MoiricRepo, RepoAction, SiteView, specs};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_ports::TraceKind;
use web_sys::HtmlDialogElement;

pub fn wire(ctx: &Rc<RefCell<RuntimeCtx>>) {
    let doc = ctx.borrow().doc.clone();

    if let Ok(btns) = doc.query_selector_all("#mrail .rb") {
        for i in 0..btns.length() {
            if let Some(node) = btns.item(i)
                && let Ok(el) = node.dyn_into::<web_sys::Element>()
            {
                let slug = el.get_attribute("data-m").unwrap_or_default();
                let ctx_c = Rc::clone(ctx);
                let cb = Closure::<dyn FnMut()>::new(move || {
                    if let Some(repo) = repo_from_slug(&slug) {
                        {
                            let c = ctx_c.borrow();
                            trace::emit(
                                &c.win,
                                &c.trace_id,
                                trace::trace_site(c.state.site == SiteView::Moiric),
                                TraceKind::RepoSelect { repo },
                            );
                        }
                        select_repo(&ctx_c, repo);
                    }
                });
                let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
                cb.forget();
            }
        }
    }

    if let Some(btn) = el_by_id(&doc, "btn-inspect-ir") {
        let ctx_c = Rc::clone(ctx);
        let cb = Closure::<dyn FnMut()>::new(move || {
            let c = ctx_c.borrow();
            let spec = specs::repo_spec(&c.state);
            let val = graph_ir::validate(&spec);
            let payload = serde_json::json!({
                "valid": val.is_ok(),
                "spec": spec,
            });
            if let Some(pre) = el_by_id(&c.doc, "ir-dlg-json") {
                pre.set_text_content(Some(
                    &serde_json::to_string_pretty(&payload).unwrap_or_default(),
                ));
            }
            if let Some(dlg) = el_by_id(&c.doc, "ir-dialog")
                && let Ok(d) = dlg.dyn_into::<HtmlDialogElement>()
            {
                let _ = d.show_modal();
            }
            trace::emit(
                &c.win,
                &c.trace_id,
                trace::trace_site(c.state.site == SiteView::Moiric),
                TraceKind::InspectIr { repo: c.state.repo },
            );
        });
        let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    if let Some(btn) = el_by_id(&doc, "ir-dlg-close") {
        let doc_c = doc.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            if let Some(dlg) = el_by_id(&doc_c, "ir-dialog")
                && let Ok(d) = dlg.dyn_into::<HtmlDialogElement>()
            {
                d.close();
            }
        });
        let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    if let Some(btn) = el_by_id(&doc, "led-clear") {
        let ctx_c = Rc::clone(ctx);
        let cb = Closure::<dyn FnMut()>::new(move || {
            let mut c = ctx_c.borrow_mut();
            c.state.ledger.clear();
            c.state.ledger_seq = 0;
            c.state.ledger_prev = String::from("00000000");
            if let Some(led) = el_by_id(&c.doc, "led") {
                led.set_inner_html("");
            }
        });
        let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    select_repo(ctx, MoiricRepo::HexCore);
}

fn repo_from_slug(slug: &str) -> Option<MoiricRepo> {
    MoiricRepo::ALL.into_iter().find(|r| r.slug() == slug)
}

fn repo_details(repo: MoiricRepo) -> (&'static str, &'static str, Vec<(&'static str, RepoAction)>) {
    match repo {
        MoiricRepo::HexCore => (
            "State-machine agent runtime in no_std Rust. Takes a CoreInput, steps through nine phases, and emits EffectCommand descriptors with no clock, filesystem, or sockets.",
            "Verified requires an OracleWarrantProof (pre-image exit != 0, patched exit == 0).",
            vec![
                ("run turn", RepoAction::HexCoreTurn),
                ("mint warrant", RepoAction::HexCoreWarrant),
                ("mutate digest", RepoAction::HexCoreMutateDigest),
            ],
        ),
        MoiricRepo::Milieu => (
            "Client workbench for a headless HexCore daemon. milieu-bridge speaks hexcore-protocol over a Unix domain socket with MILIEU_VCR replay, driving a Ratatui TUI and loopback SSE gateway.",
            "HexCore owns policy and approvals; Milieu renders typed protocol streams.",
            vec![
                ("request approval", RepoAction::MilieuRequestApproval),
                ("approve", RepoAction::MilieuApprove),
                ("replay vcr", RepoAction::MilieuReplayVcr),
            ],
        ),
        MoiricRepo::Nomos => (
            "Compares live Linux host state (D-Bus, netlink, systemd) against a compiled Canon, builds a deterministic DAG in nomos-warp, and checks observed postconditions after apply.",
            "trace reports drift without touching the host; repeat enforce on a converged host is a no-op.",
            vec![
                ("inject drift", RepoAction::NomosInjectDrift),
                ("run trace", RepoAction::NomosTrace),
                ("enforce now", RepoAction::NomosEnforce),
            ],
        ),
        MoiricRepo::FabricO11y => (
            "Linux host and agent observability toolkit separating local Spindle custody logs from canonical query projections over authenticated SSH tunnels.",
            "Telemetry stays buffered in Spindle across dropped links until the projection catches up.",
            vec![("cut link", RepoAction::FabricToggleLink)],
        ),
        MoiricRepo::Realms => (
            "Living Monographs compose claims over a shared, versioned body of immutable evidence behind Lean 4 and Z3 publication checks.",
            "Every published claim links back to a pinned evidence reference.",
            vec![
                ("publish cited", RepoAction::RealmsPublishCited),
                ("submit uncited", RepoAction::RealmsSubmitUncited),
                ("cut edition", RepoAction::RealmsCutEdition),
            ],
        ),
        MoiricRepo::Hephaestus => (
            "Jujutsu (jj-lib) storage backend with FastCDC BLAKE3 chunks in GRNB0002 Zstd bundles, SQLite WAL LTX1 snapshots, and orthogonal MMR audit logs. Released alpha (v0.1.0-alpha.1).",
            "Decision and Observation proofs attach without rewriting commit hashes.",
            vec![
                ("write bundle", RepoAction::HephaestusWriteBundle),
                ("retry digest", RepoAction::HephaestusRetryDigest),
                ("attach verdict", RepoAction::HephaestusAttachVerdict),
            ],
        ),
    }
}

pub fn select_repo(ctx: &Rc<RefCell<RuntimeCtx>>, repo: MoiricRepo) {
    let (desc, inv, btns) = repo_details(repo);
    {
        let mut c = ctx.borrow_mut();
        let fx = c.dispatch(CoreInput::SelectRepo(repo));
        apply_effects(&c, &fx);
        c.last_moiric_sig.clear();

        if let Ok(all) = c.doc.query_selector_all("#mrail .rb") {
            for i in 0..all.length() {
                if let Some(n) = all.item(i)
                    && let Ok(el) = n.dyn_into::<web_sys::Element>()
                {
                    let sel = el.get_attribute("data-m").is_some_and(|s| s == repo.slug());
                    let _ = el.set_attribute("aria-selected", if sel { "true" } else { "false" });
                }
            }
        }
        if let Some(e) = el_by_id(&c.doc, "mt") {
            e.set_text_content(Some(repo.name()));
        }
        if let Some(e) = el_by_id(&c.doc, "mstat") {
            e.set_text_content(Some(repo.status_label()));
            e.set_class_name(if repo == MoiricRepo::Hephaestus {
                "mstatus alpha"
            } else {
                "mstatus"
            });
        }
        if let Some(e) = el_by_id(&c.doc, "ms") {
            e.set_text_content(Some(repo.layer_label()));
        }
        if let Some(e) = el_by_id(&c.doc, "mplain") {
            e.set_text_content(Some(repo.plain_summary()));
        }
        if let Some(e) = el_by_id(&c.doc, "md") {
            e.set_text_content(Some(desc));
        }
        if let Some(e) = el_by_id(&c.doc, "mi") {
            e.set_text_content(Some(inv));
        }
        if let Some(e) = el_by_id(&c.doc, "mu") {
            let _ = e.set_attribute("href", repo.repo_url());
        }
    }

    let doc = ctx.borrow().doc.clone();
    if let Some(ctl) = el_by_id(&doc, "ctl") {
        ctl.set_inner_html("");
        for (label, action) in btns {
            if let Ok(b) = doc.create_element("button") {
                let _ = b.set_attribute("type", "button");
                b.set_class_name("ghost");
                let text =
                    if action == RepoAction::FabricToggleLink && ctx.borrow().state.fb_link_cut {
                        "restore link"
                    } else {
                        label
                    };
                b.set_text_content(Some(text));
                let action_label = text.replace(' ', "_").to_ascii_lowercase();
                let ctx_c = Rc::clone(ctx);
                let cb = Closure::<dyn FnMut()>::new(move || {
                    let mut c = ctx_c.borrow_mut();
                    let repo = c.state.repo;
                    trace::emit(
                        &c.win,
                        &c.trace_id,
                        trace::trace_site(c.state.site == SiteView::Moiric),
                        TraceKind::RepoAction {
                            repo,
                            action: action_label.clone(),
                        },
                    );
                    let fx = c.dispatch(CoreInput::Action(action));
                    apply_effects(&c, &fx);
                    c.last_moiric_sig.clear();
                    if action == RepoAction::FabricToggleLink {
                        let txt = if c.state.fb_link_cut {
                            "restore link"
                        } else {
                            "cut link"
                        };
                        if let Some(el) =
                            el_by_id(&c.doc, "ctl").and_then(|ct| ct.first_element_child())
                        {
                            el.set_text_content(Some(txt));
                        }
                    }
                });
                let _ = b.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
                cb.forget();
                let _ = ctl.append_child(&b);
            }
        }
    }
}

pub fn frame(ctx: &mut RuntimeCtx, t_sec: f64, fx: &[EffectCommand]) {
    apply_effects(ctx, fx);
    let spec = specs::repo_spec(&ctx.state);
    let cw = el_by_id(&ctx.doc, "mount-moiric")
        .map(|e| e.client_width())
        .unwrap_or(560);
    match &spec {
        graph_ir::VisualSpec::Graph { .. } => {
            let sig = format!(
                "{}:{cw}:{}:{:?}",
                ctx.state.repo.slug(),
                ctx.is_light(),
                spec
            );
            if ctx.last_moiric_sig != sig {
                ctx.last_moiric_sig = sig;
                if let Some((_layout, pkts)) =
                    render_graph_svg(&ctx.doc, "mount-moiric", &spec, false, ctx.is_light())
                {
                    ctx.moiric_packets = pkts;
                }
            }
            animate_packets(&ctx.moiric_packets, t_sec);
        }
        other => {
            ctx.moiric_packets.clear();
            let sig = format!("{}:{:?}", ctx.state.repo.slug(), other);
            if ctx.last_moiric_sig != sig {
                ctx.last_moiric_sig = sig;
                if let Some(mount) = el_by_id(&ctx.doc, "mount-moiric") {
                    mount.set_inner_html(&render_tier1_html(other));
                }
            }
        }
    }
}

fn apply_effects(ctx: &RuntimeCtx, fx: &[EffectCommand]) {
    for cmd in fx {
        let EffectCommand::LedgerAppended(entry) = cmd;
        prepend_ledger(ctx, entry);
    }
}

fn prepend_ledger(ctx: &RuntimeCtx, e: &LedgerEntry) {
    let Some(led) = el_by_id(&ctx.doc, "led") else {
        return;
    };
    if let Ok(row) = ctx.doc.create_element("div") {
        row.set_inner_html(&format!(
            "<b>#{:04}</b> {}<s> &lt;-{}</s> {}",
            e.seq,
            &e.hash[..6.min(e.hash.len())],
            &e.prev[..6.min(e.prev.len())],
            esc(&e.message)
        ));
        let _ = led.prepend_with_node_1(&row);
        while led.child_element_count() > 24 {
            if let Some(last) = led.last_element_child() {
                let _ = led.remove_child(&last);
            } else {
                break;
            }
        }
    }
}
