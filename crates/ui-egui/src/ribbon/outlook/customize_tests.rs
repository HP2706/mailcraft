// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use egui::{Event, Modifiers, PointerButton, Pos2, Rect, pos2};
use serde_json::json;

use super::super::hit_id;
use crate::people_view::testing::{self, Window};

fn rect(h: &Window, kind: &str, id: u64) -> Rect {
    h.state().hit.rect(kind, id).unwrap_or_else(|| panic!("missing {kind}/{id}"))
}

fn click(h: &mut Window, kind: &str, id: u64) {
    let point = rect(h, kind, id).center();
    testing::click(h, point, PointerButton::Primary, 1);
    h.run_steps(3);
}

fn edit(h: &mut Window) {
    click(h, "outlookToolbarMenu", 0);
    click(h, "customizeToolbar", 0);
    assert!(h.state().toolbar_editor.is_some());
}

fn drag(h: &mut Window, from: Pos2, to: Pos2) {
    let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    h.input_mut().events.push(Event::PointerMoved(from));
    h.step();
    h.input_mut().events.push(button(from, true));
    h.run_steps(2);
    h.input_mut().events.push(Event::PointerMoved(from + (to - from) * 0.45));
    h.run_steps(2);
    h.input_mut().events.push(Event::PointerMoved(to));
    h.run_steps(2);
    h.input_mut().events.push(button(to, false));
    h.run_steps(3);
}

#[test]
fn the_toolbar_accepts_add_reorder_remove_and_restores_the_saved_commands() {
    let mut h = testing::window("view.mail");
    h.state_mut().execute("ui.dismissReminder", json!({"all":true})).unwrap();
    h.run_steps(3);
    edit(&mut h);
    let options = rect(&h, "toolbarOptions", 0);
    let footer = rect(&h, "toolbarDone", 0);
    let viewport = h.ctx.content_rect();
    assert!(options.right() <= viewport.right() && viewport.contains_rect(footer), "{options:?} {footer:?} in {viewport:?}");
    assert!(rect(&h, "toolbarDrop", 0).bottom() <= options.top());
    let reply = rect(&h, "toolbarOption", hit_id("mail.reply")).center();
    let delete = rect(&h, "toolbarCurrent", hit_id("mail.delete"));
    drag(&mut h, reply, pos2(delete.left() + 2.0, delete.center().y));
    assert_eq!(h.state().toolbar_editor.as_ref().unwrap()[0], "mail.reply");
    let archive = rect(&h, "toolbarCurrent", hit_id("mail.archive")).center();
    let reply = rect(&h, "toolbarCurrent", hit_id("mail.reply"));
    drag(&mut h, archive, pos2(reply.left() + 2.0, reply.center().y));
    assert_eq!(&h.state().toolbar_editor.as_ref().unwrap()[..2], &["mail.archive", "mail.reply"]);
    let delete = rect(&h, "toolbarCurrent", hit_id("mail.delete")).center();
    let options = rect(&h, "toolbarOptions", 0);
    drag(&mut h, delete, options.left_top() + egui::vec2(8.0, 5.0));
    assert!(!h.state().toolbar_editor.as_ref().unwrap().contains(&"mail.delete"));
    assert!(h.state().prefs().outlook_toolbar.is_none());
    click(&mut h, "toolbarDone", 0);
    assert!(h.state().toolbar_editor.is_none(), "Done closes the editor");
    let settings = serde_json::to_value(h.state().prefs()).unwrap();
    assert_eq!(settings["outlookToolbar"][0], "mail.archive");
    assert_eq!(settings["outlookToolbar"][1], "mail.reply");
    let stored = serde_json::from_value(settings).unwrap();
    let mut reopened = testing::window("view.mail");
    reopened.state_mut().apply_prefs(stored);
    reopened.run_steps(3);
    let archive = rect(&reopened, "ribbon", hit_id("mail.archive"));
    let reply = rect(&reopened, "ribbon", hit_id("mail.reply"));
    assert!(archive.right() <= reply.left());
    assert!(reopened.state().hit.rect("ribbon", hit_id("mail.delete")).is_none());
    edit(&mut reopened);
    click(&mut reopened, "toolbarRestore", 0);
    testing::key(&mut reopened, egui::Key::Escape);
    assert!(reopened.state().toolbar_editor.is_none());
    assert!(reopened.state().hit.rect("ribbon", hit_id("mail.delete")).is_none());
    edit(&mut reopened);
    click(&mut reopened, "toolbarRestore", 0);
    click(&mut reopened, "toolbarDone", 0);
    assert!(reopened.state().prefs().outlook_toolbar.is_none());
    assert!(reopened.state().hit.rect("ribbon", hit_id("mail.delete")).is_some());
}
