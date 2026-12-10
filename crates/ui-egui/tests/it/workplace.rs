//! The workplace build (`PdfCraftApp::workplace`): staff see only finished tools, and no AI
//! placeholders, project links or update flow, and signing offers Adobe Sign first. Each test also
//! checks the default build, so it fails if the switch stops doing anything.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_engine::catalog::{Availability, TOOL_GROUPS};
use pdfcraft_ui_egui::{LeftPanel, PdfCraftApp, QuickTool};

use crate::support::{AppHarness as _, step_collecting_urls};

const ONE_PAGE: &[u8] = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
const MY_APPS: &str = "https://launcher.myapps.microsoft.com/api/signin/";

fn harness(workplace: bool, setup: impl FnOnce(&mut PdfCraftApp) + 'static) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&cc.egui_ctx, "language", "en").unwrap();
        app.workplace = workplace;
        setup(&mut app);
        app
    });
    h.run_steps(4);
    h
}

fn with_document(workplace: bool) -> Harness<'static, PdfCraftApp> {
    harness(workplace, |app| {
        app.open_bytes(&egui::Context::default(), "one.pdf", None, ONE_PAGE.to_vec()).unwrap();
    })
}

fn shows(h: &Harness<'static, PdfCraftApp>, text: &str) -> bool {
    h.query_all_by(|n| n.label().is_some_and(|l| l.contains(text))).count() > 0
}

fn signing_area(h: &Harness<'static, PdfCraftApp>) -> bool {
    matches!(h.state().quick_tool, QuickTool::SignArea { .. })
}

#[test]
fn title_bar_has_no_project_link() {
    assert!(shows(&harness(false, |_| {}), "GitHub"), "the default build has the GitHub button");
    assert!(!shows(&harness(true, |_| {}), "GitHub"), "no GitHub button");
}

#[test]
fn no_artcraft_branding_is_shown() {
    for workplace in [false, true] {
        let h = harness(workplace, |_| {});
        assert!(!shows(&h, "ArtCraft") && !shows(&h, "Discord"), "home screen, workplace {workplace}");
        let mut h = with_document(workplace);
        h.set_option("dialog", "about").unwrap();
        h.run_steps(6);
        assert!(shows(&h, "PdfCraft"), "the About dialog is open");
        assert!(!shows(&h, "ArtCraft") && !shows(&h, "Discord"), "About dialog, workplace {workplace}");
    }
}

#[test]
fn all_tools_lists_no_ai_placeholders() {
    let expanded = |app: &mut PdfCraftApp| {
        app.set_left_open(true);
        app.left = LeftPanel::AllTools;
        app.all_tools_expanded = true;
    };
    assert!(shows(&harness(false, expanded), "AI assistant"));
    assert!(!shows(&harness(true, expanded), "AI assistant"));
}

#[test]
fn tool_panels_list_only_finished_tools() {
    // Labels of entries that don't work yet, and that no finished entry of the group shares.
    let unfinished = |id: &str| -> Vec<&'static str> {
        let Some(g) = TOOL_GROUPS.iter().find(|g| g.id == id) else { return Vec::new() };
        let items: Vec<_> = g.sections.iter().flat_map(|s| s.items.iter()).collect();
        let ready: Vec<_> = items.iter().filter(|i| i.availability == Availability::Ready).map(|i| i.label).collect();
        items.iter().filter(|i| i.availability != Availability::Ready && !ready.contains(&i.label)).map(|i| i.label).collect()
    };
    let mut default_showed_one = false;
    for g in TOOL_GROUPS.iter().filter(|g| g.id != "ai" && g.id != "edit" && !unfinished(g.id).is_empty()) {
        let id = g.id;
        let open = move |app: &mut PdfCraftApp| {
            app.set_left_open(true);
            app.left = LeftPanel::Tool(id);
        };
        let h = harness(false, open);
        default_showed_one |= unfinished(id).iter().any(|l| h.query_all_by_label(l).count() > 0) || shows(&h, "milestone");
        let h = harness(true, open);
        for label in unfinished(id) {
            assert!(h.query_all_by_label(label).count() == 0, "{id}: unfinished {label:?} is shown");
        }
        assert!(!shows(&h, "milestone"), "{id}: a milestone is mentioned");
    }
    assert!(default_showed_one, "the default build shows unfinished tools somewhere");
}

#[test]
fn project_link_and_update_check_do_nothing() {
    let mut h = harness(true, |_| {});
    for id in ["help.github", "help.check_updates"] {
        assert!(!h.execute(id), "{id} runs");
    }
    assert!(step_collecting_urls(&mut h, 3).is_empty(), "nothing was opened");
    let mut h = harness(false, |_| {});
    assert!(h.execute("help.github"), "the default build opens the repository");
    assert_eq!(step_collecting_urls(&mut h, 3), vec![pdfcraft_engine::links::GITHUB.to_string()]);
}

#[test]
fn signing_asks_to_use_adobe_sign_first() {
    let mut h = with_document(true);
    assert!(h.execute("sign.digital"));
    h.run_steps(3);
    assert!(!signing_area(&h), "signing waits for an answer");
    h.get_by_label("Open Adobe Sign").click();
    let urls = step_collecting_urls(&mut h, 4);
    assert!(urls.iter().any(|u| u.starts_with(MY_APPS)), "{urls:?}");
    assert!(!signing_area(&h) && h.query_by_label("Open Adobe Sign").is_none(), "the prompt is gone and nothing was signed here");
}

#[test]
fn every_way_to_sign_asks_first() {
    for id in ["sign.digital", "sign.certify", "sign.certify_invisible", "sign.fill.signature", "sign.fill.initials", "sign.fill.signature.change"] {
        let mut h = with_document(true);
        h.execute(id);
        h.run_steps(3);
        assert!(h.query_by_label("Open Adobe Sign").is_some(), "{id} asks first");
    }
}

#[test]
fn sign_here_instead_signs_and_stops_asking() {
    let mut h = with_document(true);
    h.execute("sign.certify");
    h.run_steps(3);
    h.get_by_label("Sign here instead").click();
    let urls = step_collecting_urls(&mut h, 4);
    assert!(signing_area(&h), "the held command ran");
    assert!(urls.is_empty(), "{urls:?}");
    h.state_mut().quick_tool = QuickTool::Select;
    h.execute("sign.digital");
    h.run_steps(3);
    assert!(signing_area(&h) && h.query_by_label("Open Adobe Sign").is_none(), "no second prompt until restart");
}

#[test]
fn cancel_signs_nothing_and_the_default_build_never_asks() {
    let mut h = with_document(true);
    h.execute("sign.digital");
    h.run_steps(3);
    h.get_by_label("Cancel").click();
    let urls = step_collecting_urls(&mut h, 4);
    assert!(!signing_area(&h) && urls.is_empty());
    let mut h = with_document(false);
    h.execute("sign.digital");
    h.run_steps(3);
    assert!(signing_area(&h) && h.query_by_label("Open Adobe Sign").is_none(), "upstream behaviour");
}

#[test]
fn fill_and_sign_offers_request_signatures() {
    let open = |app: &mut PdfCraftApp| {
        app.set_left_open(true);
        app.left = LeftPanel::Tool("fill_sign");
    };
    assert!(harness(false, open).query_by_label("Request signatures (Adobe Sign)").is_none());
    let mut h = harness(true, open);
    h.get_by_label("Request signatures (Adobe Sign)").click();
    let urls = step_collecting_urls(&mut h, 3);
    assert!(urls.iter().any(|u| u.starts_with(MY_APPS)), "{urls:?}");
}
