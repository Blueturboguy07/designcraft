//! Help › Report a Bug. A test binary of its own: the page is one switch for the whole process.

use designcraft_ui_egui::{DesignApp, Services, menus};
use serde_json::{Value, json};

#[test]
fn report_a_bug_opens_from_help_stops_commands_and_closes_for_unsaved_work() {
    let mut app = DesignApp::new(designcraft_engine::Session::new(), Services::default());
    let ctx = egui::Context::default();
    app.run("file.new", json!({})).unwrap();
    let (_, help) = menus::native_menu_tree().into_iter().find(|(title, _)| *title == "Help").unwrap();
    assert!(help.iter().any(|i| matches!(i, menus::Item::Cmd { label, id, .. } if label == "Report a Bug" && id == "help.issues")));
    menus::activate_native(&mut app, &ctx, "help.issues", &Value::Null);
    assert!(craft_publik::report::is_open());

    // The menu bar of a Mac: only Quit and the rows for the page's text are on, and no other command runs.
    let on = ["app.quit", "edit.cut", "edit.copy", "edit.paste", "edit.selectAll", "file.new"].map(|id| menus::native_menu_enabled(&app, &ctx, id));
    assert_eq!(on, [true, true, true, true, true, false]);
    menus::activate_native(&mut app, &ctx, "file.close", &Value::Null);
    assert_eq!(app.session.documents().len(), 1);

    app.run("frame.create", json!({"rect": [72, 72, 300, 200], "content": "text", "text": "Hello"})).unwrap();
    let mut raw = egui::RawInput::default();
    raw.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    let mut out = ctx.run_ui(raw, |ui| app.logic(ui.ctx()));
    out.textures_delta.clear();
    assert!(app.ui.dialog.is_some() && !craft_publik::report::is_open());
}
