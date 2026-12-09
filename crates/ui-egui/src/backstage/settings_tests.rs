// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use egui::PointerButton;
use egui_kittest::kittest::Queryable as _;
use serde_json::json;

use crate::MailApp;
use crate::people_view::testing;

type Window = egui_kittest::Harness<'static, MailApp>;

fn open() -> Window {
    let mut w = testing::window("view.mail");
    let item = crate::menubar::app_items().into_iter().find(|item| item.label == "Settings…").unwrap();
    crate::menubar::run(w.state_mut(), &item.action, String::new);
    w.run_steps(4);
    assert_eq!(w.state().ui.backstage_page, "settings");
    w
}

fn click(w: &mut Window, kind: &str, id: u64) {
    let rect = w.state().hit.rect(kind, id).expect("control on screen");
    testing::click(w, rect.center(), PointerButton::Primary, 1);
    w.run_steps(4);
}

#[test]
fn the_mac_menu_opens_settings_and_changes_the_same_reading_preference_as_options() {
    let mut w = open();
    click(&mut w, "settingsCategory", crate::ribbon::hit_id("settings/reading"));
    assert_eq!(w.state().ui.backstage_page, "settings/reading");
    let mark = w.state().session.prefs.mark_read_on_open;
    w.get_by_label("Mark a message as read when it is opened in the reading pane").click();
    w.run_steps(4);
    assert_eq!(w.state().session.prefs.mark_read_on_open, !mark);
    click(&mut w, "settingsShowAll", 0);
    assert_eq!(w.state().ui.backstage_page, "settings");
    click(&mut w, "settingsClose", 0);
    assert!(!w.state().ui.backstage);
    w.state_mut().execute("ui.backstage", json!({"value": true, "page": "options"})).unwrap();
    w.run_steps(4);
    assert!(w.state().hit.rect("optionStartView", 0).is_some());
}

#[test]
fn the_settings_search_filters_categories_and_show_all_restores_them() {
    let mut w = open();
    click(&mut w, "settingsSearch", 0);
    w.event(egui::Event::Text("signat".into()));
    w.run_steps(5);
    let category = |w: &Window, page: &str| w.state().hit.rect("settingsCategory", crate::ribbon::hit_id(page)).is_some();
    assert!(category(&w, "settings/signatures"));
    assert!(!category(&w, "settings/general"));
    click(&mut w, "settingsCategory", crate::ribbon::hit_id("settings/signatures"));
    assert_eq!(w.state().ui.backstage_page, "settings/signatures");
    click(&mut w, "settingsShowAll", 0);
    assert!(category(&w, "settings/general"));
}
