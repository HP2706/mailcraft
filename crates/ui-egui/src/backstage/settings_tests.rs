// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use egui::{PointerButton, accesskit::Role};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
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
fn the_mac_menu_opens_accounts_and_sidebar_history_restores_the_same_reading_preference() {
    let mut w = open();
    assert_eq!(w.get_by_role_and_label(Role::TreeItem, "Accounts").accesskit_node().is_selected(), Some(true));
    assert!(w.query_by_label("Mail Accounts").is_some());
    let bounds = w.state().hit.rect("settingsWindow", 0).unwrap();
    assert_eq!(bounds.size(), egui::vec2(808.0, 626.0));
    assert!(w.get_by_role_and_label(Role::TreeItem, "Reading").rect().right() <= w.state().hit.rect("settingsDetail", 0).unwrap().left());
    click(&mut w, "settingsCategory", crate::ribbon::hit_id("settings/reading"));
    assert_eq!(w.state().ui.backstage_page, "settings/reading");
    let mark = w.state().session.prefs.mark_read_on_open;
    click(&mut w, "settingsMarkRead", 0);
    w.get_by_label(if mark { "Manually" } else { "When selection changes" }).click();
    w.run_steps(4);
    assert_eq!(w.state().session.prefs.mark_read_on_open, !mark);
    click(&mut w, "settingsBack", 0);
    assert_eq!(w.state().ui.backstage_page, "settings/accounts");
    click(&mut w, "settingsForward", 0);
    assert_eq!(w.state().ui.backstage_page, "settings/reading");
    click(&mut w, "settingsClose", 0);
    assert!(!w.state().ui.backstage);
    w.state_mut().execute("ui.backstage", json!({"value": true, "page": "options"})).unwrap();
    w.run_steps(4);
    assert!(w.state().hit.rect("optionStartView", 0).is_some());
}

#[test]
fn reading_controls_rearrange_the_pane_and_restore_inbox_grouping_after_restart() {
    let mut w = open();
    click(&mut w, "settingsCategory", crate::ribbon::hit_id("settings/reading"));
    click(&mut w, "settingsPane", crate::ribbon::hit_id("bottom"));
    assert_eq!(w.state().session.view.reading_pane, mailcraft_engine::Pane::Bottom);
    w.get_by_role_and_label(Role::CheckBox, "Sort Messages into Focused and Other").click();
    w.run_steps(4);
    assert!(!w.state().ui.focused_inbox && w.state().session.inbox_tab().is_none());
    let saved = serde_json::to_value(w.state().prefs()).unwrap();
    let mut reopened = testing::window("view.mail");
    reopened.state_mut().apply_prefs(serde_json::from_value(saved).unwrap());
    reopened.run_steps(4);
    assert!(!reopened.state().ui.focused_inbox && reopened.state().session.inbox_tab().is_none());
    assert_eq!(reopened.state().session.view.reading_pane, mailcraft_engine::Pane::Bottom);
    reopened.state_mut().execute("ui.focusedInbox", json!({"value":true})).unwrap();
    assert!(reopened.state().session.inbox_tab().is_some());
}

#[test]
fn appearance_changes_the_window_and_the_same_accent_that_the_mailbox_uses() {
    fn fills(shape: &egui::Shape, bounds: egui::Rect, color: egui::Color32) -> bool {
        match shape {
            egui::Shape::Vec(children) => children.iter().any(|child| fills(child, bounds, color)),
            egui::Shape::Rect(r) => {
                r.fill == color
                    && r.rect.contains(bounds.center())
                    && (r.rect.width() - bounds.width()).abs() <= 2.0
                    && (r.rect.height() - bounds.height()).abs() <= 2.0
            }
            _ => false,
        }
    }
    let mut w = open();
    click(&mut w, "settingsCategory", crate::ribbon::hit_id("settings/appearance"));
    for (name, background) in [("Dark", egui::Color32::from_gray(31)), ("Light", egui::Color32::WHITE)] {
        w.get_by_role_and_label(Role::RadioButton, name).click();
        w.run_steps(5);
        let bounds = w.state().hit.rect("settingsWindow", 0).unwrap();
        assert!(w.output().shapes.iter().any(|shape| fills(&shape.shape, bounds, background)), "Settings window in {name}");
    }
    w.get_by_role_and_label(Role::RadioButton, "Purple theme").click();
    w.run_steps(4);
    assert_eq!(w.state().ui.accent, crate::theme::Accent::Custom);
    assert_eq!(w.state().ui.custom_accent, Some(egui::Color32::from_rgb(152, 1, 250)));
    assert_eq!(w.get_by_role_and_label(Role::RadioButton, "Purple theme").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
}

#[test]
fn settings_outline_search_opens_a_result_and_restores_the_full_sidebar() {
    let mut w = open();
    click(&mut w, "settingsSearch", 0);
    w.event(egui::Event::Text("signat".into()));
    w.run_steps(5);
    assert!(w.query_by_role_and_label(Role::TreeItem, "Signatures").is_some());
    assert!(w.query_by_role_and_label(Role::TreeItem, "Appearance").is_none());
    w.key_press(egui::Key::Escape);
    w.run_steps(3);
    assert!(w.state().ui.backstage && w.query_by_role_and_label(Role::TreeItem, "Appearance").is_some());
    w.get_by_role_and_label(Role::TreeItem, "Signatures").focus();
    w.run_steps(2);
    w.key_press(egui::Key::Enter);
    w.run_steps(4);
    assert_eq!(w.state().ui.backstage_page, "settings/signatures");
    assert!(w.query_by_role_and_label(Role::TreeItem, "Appearance").is_some());
}

#[test]
fn a_narrow_settings_window_switches_between_its_outline_and_the_selected_detail() {
    let mut w = open();
    w.set_size(egui::vec2(420.0, 640.0));
    w.run_steps(5);
    assert!(w.state().hit.rect("settingsDetail", 0).is_some());
    click(&mut w, "settingsSidebar", 0);
    assert!(w.state().hit.rect("settingsDetail", 0).is_none());
    click(&mut w, "settingsCategory", crate::ribbon::hit_id("settings/reading"));
    assert!(w.state().hit.rect("settingsDetail", 0).is_some());
    assert!(w.state().hit.rect("settingsMarkRead", 0).is_some());
}

#[test]
fn hiding_sender_images_reclaims_the_list_gutter_without_changing_remote_picture_privacy() {
    let mut w = open();
    let rows = w.state_mut().session.rows();
    let id = rows.iter().map(|r| r.id).find(|id| w.state().hit.rect("messageAvatar", *id).is_some()).expect("visible avatar");
    let sender_x = |w: &Window| w.state().hit.rect("messageSender", id).unwrap().left();
    let pictured = sender_x(&w);
    let remote = w.state().ui.sender_images;
    click(&mut w, "settingsCategory", crate::ribbon::hit_id("settings/message-list"));
    w.get_by_role_and_label(Role::CheckBox, "Show sender image").click();
    w.run_steps(4);
    assert!(w.state().hit.rect("messageAvatar", id).is_none());
    assert!(sender_x(&w) + 35.0 < pictured);
    assert_eq!(w.state().ui.sender_images, remote);

    let prefs = serde_json::to_value(w.state().prefs()).unwrap();
    assert_eq!(prefs["showSenderImage"], false);
    let mut reopened = testing::window("view.mail");
    reopened.state_mut().apply_prefs(serde_json::from_value(prefs.clone()).unwrap());
    reopened.run_steps(3);
    assert!(reopened.state().hit.rect("messageAvatar", id).is_none());
    let mut legacy = prefs;
    legacy.as_object_mut().unwrap().remove("showSenderImage");
    reopened.state_mut().apply_prefs(serde_json::from_value(legacy).unwrap());
    reopened.run_steps(3);
    assert!(reopened.state().hit.rect("messageAvatar", id).is_some());
    assert!((sender_x(&reopened) - pictured).abs() <= 1.0);
    assert_eq!(reopened.state().ui.sender_images, remote);
}
