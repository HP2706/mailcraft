// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use egui::PointerButton;
use mailcraft_engine::Module;
use serde_json::json;

use crate::people_view::testing::{self, Window};

fn click(h: &mut Window, target: &str, id: u64) {
    let rect = h.state().hit.rect(target, id).unwrap_or_else(|| panic!("missing {target} {id}"));
    testing::click(h, rect.center(), PointerButton::Primary, 1);
    h.run_steps(3);
}

#[test]
fn the_day_pane_navigates_without_leaving_mail_and_opens_appointments() {
    let mut h = testing::window("view.mail");
    h.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    let today = h.state().session.today();
    let tomorrow = today.add_days(1);
    let id = h
        .state_mut()
        .execute(
            "calendar.new",
            json!({
                "title":"Agenda test appointment", "start":format!("{}T09:00", tomorrow.iso()), "end":format!("{}T09:30", tomorrow.iso())
            }),
        )
        .unwrap()["id"]
        .as_u64()
        .unwrap();
    h.state_mut().execute("view.mail", json!({})).unwrap();
    h.run_steps(3);
    click(&mut h, "myDay", 0);
    assert!(h.state().hit.rect("myDayPane", 0).is_some());
    click(&mut h, "myDayDateNext", 0);
    assert_eq!(h.state().my_day_date, Some(tomorrow));
    assert_eq!(h.state().session.view.module, Module::Mail);
    click(&mut h, "myDayEvent", id);
    assert!(h.state().windows.of_event(id).is_some());
}

#[test]
fn a_new_appointment_is_only_a_draft_and_the_compact_agenda_can_be_closed() {
    let mut h = testing::window("view.mail");
    h.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    h.set_size(egui::vec2(640.0, 700.0));
    h.run_steps(3);
    click(&mut h, "myDayToggle", 0);
    click(&mut h, "myDayDatePrevious", 0);
    assert_eq!(h.state().my_day_date, Some(h.state().session.today().add_days(-1)));
    let count = h.state().session.mailbox.events.len();
    let windows = h.state().windows.len();
    click(&mut h, "myDayNewEvent", 0);
    assert_eq!(h.state().windows.len(), windows + 1);
    assert_eq!(h.state().session.mailbox.events.len(), count);
    h.state_mut().execute("ui.closeWindow", json!({})).unwrap();
    h.run_steps(3);
    click(&mut h, "myDayClose", 0);
    assert!(!h.state().ui.my_day_open);
    assert!(h.state().hit.rect("myDayPane", 0).is_none());
}
