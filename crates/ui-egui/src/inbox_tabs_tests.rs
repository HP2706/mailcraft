// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use egui::PointerButton;
use mailcraft_model::{FolderKind, InboxClass};
use serde_json::json;

use crate::people_view::testing::{self, Window};

fn includes(h: &mut Window, id: u64) -> bool {
    h.state_mut().session.rows().iter().any(|row| row.id == id || row.members.contains(&id))
}

fn click_tab(h: &mut Window, index: u64) {
    let pos = h.state().hit.rect("inboxTab", index).unwrap().center();
    testing::click(h, pos, PointerButton::Primary, 1);
    h.run_steps(3);
}

#[test]
fn the_inbox_tabs_partition_mail_independently_of_filters_and_search() {
    let mut h = testing::window("view.mail");
    let app = h.state_mut();
    app.execute("ui.dismissReminder", json!({"all":true})).unwrap();
    let inbox = app.session.view.folder;
    let newsletter = app.session.mailbox.messages_in(inbox).find(|m| m.inference_classification == Some(InboxClass::Other)).unwrap();
    let (other, subject) = (newsletter.id, newsletter.subject.clone());
    let ordinary = app.session.mailbox.messages_in(inbox).find(|m| m.inference_classification.is_none()).unwrap().id;
    let account = app.session.mailbox.folder(inbox).unwrap().account;
    let sent = app.session.mailbox.folder_of_kind(account, FolderKind::Sent).unwrap();
    h.run_steps(3);
    assert!(includes(&mut h, ordinary));
    assert!(!includes(&mut h, other));
    click_tab(&mut h, 1);
    let summary = h.state_mut().execute("mail.get", json!({"id":other})).unwrap();
    assert_eq!(summary["inferenceClassification"], "other");
    assert!(includes(&mut h, other));
    assert!(!includes(&mut h, ordinary));
    h.state_mut().execute("view.filter", json!({"value":"unread"})).unwrap();
    assert!(!includes(&mut h, other), "the sample newsletter is read");
    click_tab(&mut h, 0);
    assert_eq!(h.state().session.view.filter, mailcraft_engine::Filter::Unread);
    h.state_mut().execute("view.filter", json!({"value":"all"})).unwrap();
    h.state_mut().execute("view.search", json!({"query":subject})).unwrap();
    h.run_steps(3);
    assert!(includes(&mut h, other), "a search spans both tabs");
    assert!(h.state().hit.rect("inboxTab", 0).is_none());
    h.state_mut().execute("folder.select", json!({"id":sent})).unwrap();
    h.run_steps(3);
    assert!(h.state().hit.rect("inboxTab", 0).is_none());
    assert!(h.state().hit.rect("listTab", 0).is_some());
}

#[test]
fn opening_an_inbox_message_from_an_alert_follows_its_tab() {
    let mut h = testing::window("view.mail");
    let app = h.state_mut();
    app.execute("ui.dismissReminder", json!({"all":true})).unwrap();
    let inbox = app.session.view.folder;
    let other = app.session.mailbox.messages_in(inbox).find(|m| m.inference_classification == Some(InboxClass::Other)).unwrap().id;
    let focused = app.session.mailbox.messages_in(inbox).find(|m| m.inference_classification.is_none()).unwrap().id;
    app.execute("view.filter", json!({"value":"unread"})).unwrap();
    for (id, tab) in [(other, InboxClass::Other), (focused, InboxClass::Focused)] {
        h.state_mut().execute("mail.select", json!({"id":id, "elsewhere":true})).unwrap();
        h.run_steps(2);
        assert_eq!(h.state().session.inbox_tab(), Some(tab));
        assert_eq!(h.state().session.sel.focus(), Some(id));
        assert!(includes(&mut h, id));
    }
}
