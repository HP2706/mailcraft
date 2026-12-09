// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn the_two_calendar_layouts_expose_their_own_hour_and_date_geometry() {
    let mut rig = Rig::sample();
    for (mode, hour_height, all_day_height, has_zone) in [("outlook", 80.0, 44.0, true), ("classic", 48.0, 25.0, false)] {
        rig.run("ui.ribbonMode", json!({"value": mode}));
        rig.run("view.week", json!({}));
        let zones: Zones = rig.ctx.data(|data| data.get_temp(egui::Id::unique(ZONES_ID))).unwrap();
        assert_eq!(zones.hours.unwrap().scale.hour_h, hour_height);
        assert_eq!(zones.all_day.unwrap().1.height(), all_day_height);
        assert_eq!(rig.app.hit.rect("zoneLabel", 1).is_some(), has_zone);
    }
}

#[test]
fn the_modern_sample_keeps_explicit_week_and_clock_choices() {
    let mut rig = Rig::sample();
    rig.app.services.system_time_locale = Some("en-US".to_string());
    rig.app.services.outlook_calendar_sample = true;
    rig.run("ui.ribbonMode", json!({"value": "outlook"}));
    assert_eq!((rig.app.session.prefs.week_start, rig.app.session.prefs.twelve_hour), (Weekday::Mon, false));
    assert_eq!(rig.app.session.date_region.as_deref(), Some("US"));
    rig.run("ui.ribbonMode", json!({"value":"classic"}));
    assert_eq!((rig.app.session.prefs.week_start, rig.app.session.prefs.twelve_hour), (Weekday::Sun, true));
    rig.app.session.prefs.week_start_chosen = Some(true);
    rig.app.session.prefs.clock_chosen = Some(true);
    rig.run("ui.ribbonMode", json!({"value":"outlook"}));
    assert_eq!((rig.app.session.prefs.week_start, rig.app.session.prefs.twelve_hour), (Weekday::Sun, true));
}

#[test]
fn modern_week_hit_testing_and_dragging_follow_the_variable_day_widths() {
    let mut rig = Rig::sample();
    rig.run("ui.ribbonMode", json!({"value": "outlook"}));
    rig.run("view.week", json!({}));
    let today = rig.app.session.today();
    let cell = |rig: &Rig, day: Date| rig.day("allDay", day).unwrap();
    let past = cell(&rig, today.add_days(-1));
    let current = cell(&rig, today);
    let future = cell(&rig, today.add_days(1));
    assert!((current.width() / past.width() - 1.8).abs() < 0.02);
    assert!((future.width() / past.width() - 1.5).abs() < 0.02);
    let event = rig.at("Write release notes");
    let from = event.center();
    let to = pos2(future.left() + 3.0, from.y);
    rig.drag(from, to);
    assert_eq!(rig.target().map(|(start, _, _)| start.date), Some(today.add_days(1)));
    rig.key(egui::Key::Escape);
    rig.drop_at(to);
    rig.run("view.next", json!({}));
    let next = today.add_days(7);
    assert!((cell(&rig, next.add_days(-1)).width() - cell(&rig, next).width()).abs() < 0.1);
}

#[test]
fn modern_workday_pins_open_the_plan_and_its_schedule_settings() {
    let mut rig = Rig::sample();
    rig.run("ui.ribbonMode", json!({"value": "outlook"}));
    rig.run("view.week", json!({}));
    let monday = rig.app.session.today().start_of_week(Weekday::Mon);
    let pin = rig.day("workLocation", monday).unwrap();
    assert!(rig.day("workLocation", monday.add_days(5)).is_none());
    rig.click(pin.center(), 1);
    assert!(rig.app.hit.rect("workPlanLocation", 0).is_some());
    let settings = rig.app.hit.rect("workPlanSettings", 0).unwrap();
    rig.click(settings.center(), 1);
    assert!(rig.app.ui.backstage);
    assert_eq!(rig.app.ui.backstage_page, "settings/work-schedule");
}

#[test]
fn one_click_opens_modern_event_details_and_edit_opens_the_same_event() {
    let mut rig = Rig::sample();
    rig.run("ui.ribbonMode", json!({"value":"outlook"}));
    rig.run("view.week", json!({}));
    let event = rig.event("Write release notes").id;
    let card = rig.at("Write release notes");
    rig.click(card.center(), 1);
    assert_eq!(rig.app.session.sel.event, Some(event));
    assert!(rig.app.hit.rect("eventDetails", event).is_some());
    assert!(rig.app.windows.of_event(event).is_none());
    rig.key(egui::Key::Escape);
    assert!(rig.app.hit.rect("eventDetails", event).is_none());
    rig.frames(30);
    rig.click(card.center(), 1);
    let edit = rig.app.hit.rect("eventDetailsOpen", event).unwrap();
    rig.click(edit.center(), 1);
    assert!(rig.app.windows.of_event(event).is_some() || rig.dialog() == Some("editEvent"));
}

#[test]
fn one_click_on_a_free_modern_day_opens_an_unsaved_draft() {
    let mut rig = Rig::sample();
    rig.run("ui.ribbonMode", json!({"value":"outlook"}));
    rig.run("view.week", json!({}));
    let count = rig.app.session.mailbox.events.len();
    let free_day = rig.day("allDay", rig.app.session.today().add_days(1)).unwrap();
    rig.click(free_day.center(), 1);
    assert_eq!(rig.app.windows.new_events(), 1);
    assert_eq!(rig.app.session.mailbox.events.len(), count);
}
