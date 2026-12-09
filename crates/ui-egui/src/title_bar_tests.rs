// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The title row is compact (#1158): the search box, the account's picture and the buttons fit a
//! row of 36 points, and the tabs and the ribbon start right under it, so the message list and
//! the reading pane keep the height.

use serde_json::json;

use crate::people_view::testing;

#[test]
fn the_title_row_is_compact_and_the_tabs_follow_it() {
    for theme in ["light", "dark"] {
        let mut h = testing::window("view.mail");
        let _ = h.state_mut().execute("ui.dismissReminder", json!({"all": true}));
        h.state_mut().execute("ui.ribbonMode", json!({"value": "simplified"})).unwrap();
        h.state_mut().execute("ui.theme", json!({"value": theme})).unwrap();
        h.run_steps(4);
        if let Ok(dir) = std::env::var("MAILCRAFT_SHOTS_DIR") {
            h.render().unwrap().save(std::path::Path::new(&dir).join(format!("title-row-{theme}.png"))).unwrap();
        }
        assert!(h.state().search_box_shown, "the search box is in the row");
        // The numbers are the ones the row is meant to have (36 points, a box of 28), not the
        // constants, so that a row made taller again fails here.
        let search = h.state().hit.rect("searchBox", 0).expect("the search box");
        assert!((search.height() - 28.0).abs() < 0.5, "{theme}: the box is 28 points high, {search:?}");
        let row_bottom = search.center().y + 18.0;
        // Under the row come the tabs (30 points) and then the ribbon's card, 13 points further
        // down: 43 in all. A taller row (48 points, as before) would put New Email 49 down.
        let new_mail = h.state().hit.rect("ribbon", crate::ribbon::hit_id("mail.new")).expect("New Email in the ribbon");
        let below = new_mail.min.y - row_bottom;
        assert!((40.0..46.0).contains(&below), "{theme}: New Email {below} points under the row");
    }
}

/// Geometry measured from the sanitized 1512×949 Outlook for Mac reference in logical points.
#[test]
fn outlook_title_and_command_bar_match_the_reference_geometry() {
    let mut h = testing::full_window("view.mail");
    h.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    h.set_size(egui::vec2(1512.0, 949.0));
    h.run_steps(4);
    let search = h.state().hit.rect("searchBox", 0).unwrap();
    assert!(search.center().distance(egui::pos2(756.0, 26.0)) < 1.0, "{search:?}");
    assert!((search.width() - 605.0).abs() < 1.0 && (search.height() - 36.0).abs() < 0.5);
    let bar = h.state().hit.rect("ribbonBand", 0).unwrap();
    assert!((bar.top() - 52.0).abs() < 0.5 && (bar.bottom() - 104.0).abs() < 0.5, "{bar:?}");
    for key in [
        "view.folderPane",
        "mail.new",
        "mail.delete",
        "mail.archive",
        "moveMessages",
        "mail.toggleFlag",
        "mail.toggleRead",
        "ui.sync",
        "junk.blockSender",
    ] {
        let control = h.state().hit.rect("ribbon", crate::ribbon::hit_id(key)).unwrap_or_else(|| panic!("{key}"));
        assert!(bar.contains_rect(control), "{key} {control:?}");
    }
}

#[test]
fn outlook_toolbar_can_collapse_folders_and_compose_at_a_narrow_width() {
    let mut h = testing::window("view.mail");
    h.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    h.set_size(egui::vec2(640.0, 700.0));
    h.run_steps(4);
    let control = |h: &testing::Window, key: &str| h.state().hit.rect("ribbon", crate::ribbon::hit_id(key)).unwrap().center();
    let before = h.state().session.view.folder_pane;
    let toggle = control(&h, "view.folderPane");
    testing::click(&mut h, toggle, egui::PointerButton::Primary, 1);
    assert_ne!(h.state().session.view.folder_pane, before);
    let compose = control(&h, "mail.new");
    testing::click(&mut h, compose, egui::PointerButton::Primary, 1);
    assert!(h.state().session.compose_id().is_some());
    assert_eq!(h.state().ui.tab, "Message");
    for key in ["mail.new", "compose.send", "compose.discard", "ui.attach"] {
        assert!(h.state().hit.rect("ribbon", crate::ribbon::hit_id(key)).is_some(), "{key}");
    }
    assert!(h.state().hit.rect("outlookToolbarMenu", 0).is_some());
    let draft = h.state().session.compose_id();
    h.state_mut().execute("view.calendar", json!({})).unwrap();
    h.run_steps(3);
    assert_eq!(h.state().ui.tab, "Home");
    assert!(h.state().hit.rect("calendarViewMenu", 0).is_some());
    assert!(h.state().hit.rect("ribbon", crate::ribbon::hit_id("compose.send")).is_none());
    h.state_mut().execute("view.mail", json!({})).unwrap();
    h.run_steps(3);
    assert_eq!(h.state().session.compose_id(), draft);
    assert_eq!(h.state().ui.tab, "Message");
}

#[test]
fn the_calendar_view_menu_shows_three_days_and_moves_by_three_days() {
    use egui_kittest::kittest::{NodeT as _, Queryable as _};
    let mut h = testing::window("view.calendar");
    h.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    h.run_steps(3);
    let bar = h.state().hit.rect("ribbonBand", 0).unwrap();
    let picker = h.state().hit.rect("calendarViewMenu", 0).unwrap();
    assert!(bar.contains_rect(picker), "calendar navigation belongs in the command bar");
    let start = h.state().session.view.date.start_of_month();
    assert!(h.state().hit.rect("miniMonth", start.to_days() as u64).is_some());
    assert!(h.state().hit.rect("miniMonth", start.add_months(1).to_days() as u64).is_none());
    let filter = h.state().hit.rect("calendarFilterMenu", 0).unwrap();
    assert!(bar.contains_rect(filter));
    testing::click(&mut h, filter.center(), egui::PointerButton::Primary, 1);
    h.run_steps(3);
    h.get_by_label("Meetings").click();
    h.run_steps(3);
    assert_eq!(h.state().ui.calendar_filter, crate::calendar_view::CalendarFilter::Meetings);
    let at = picker.center();
    testing::click(&mut h, at, egui::PointerButton::Primary, 1);
    h.run_steps(3);
    h.get_by_label("Three Day").click();
    h.run_steps(3);
    let session = &h.state().session;
    let (from, to) = mailcraft_engine::cmd::view::calendar_range(session);
    assert_eq!(to, from.add_days(2));
    h.state_mut().execute("view.next", json!({})).unwrap();
    assert_eq!(mailcraft_engine::cmd::view::calendar_range(&h.state().session), (from.add_days(3), to.add_days(3)));
}

#[test]
fn the_calendar_list_selects_occurrences_and_preserves_its_range() {
    use egui_kittest::kittest::{NodeT as _, Queryable as _};
    use mailcraft_engine::cmd::{calendar::occurrences, view::calendar_range};

    let mut h = testing::window("view.calendar");
    h.state_mut().execute("ui.dismissReminder", json!({"all":true})).unwrap();
    h.state_mut().execute("ui.calendarFilter", json!({"filter":"allDay"})).unwrap();
    h.run_steps(3);
    let picker = h.state().hit.rect("calendarViewMenu", 0).unwrap();
    testing::click(&mut h, picker.center(), egui::PointerButton::Primary, 1);
    h.run_steps(3);
    h.get_by_label("List").click();
    h.run_steps(3);
    assert_eq!(h.state().session.view.calendar, mailcraft_engine::CalView::Week);
    assert!(h.state().session.view.calendar_list && h.state().hit.rect("calendarList", 0).is_some());
    assert!(!h.state().enabled("ui.calendarFilter"));
    assert!(h.state_mut().execute("ui.calendarFilter", json!({"filter":"meetings"})).is_err());

    let (from, to) = calendar_range(&h.state().session);
    let occurrence = occurrences(&h.state().session, from, to).into_iter().next().unwrap();
    let row = h.state().hit.rect("event", occurrence.event).unwrap();
    testing::click(&mut h, row.center(), egui::PointerButton::Primary, 1);
    h.run_steps(2);
    assert_eq!(h.state().session.sel.event, Some(occurrence.event));
    h.state_mut().execute("view.next", json!({})).unwrap();
    assert!(h.state().session.view.calendar_list);
    assert_eq!(calendar_range(&h.state().session).0, from.add_days(7));

    let saved = h.state().prefs();
    h.state_mut().execute("view.days", json!({"count":3})).unwrap();
    assert!(!h.state().session.view.calendar_list);
    assert!(h.state().enabled("ui.calendarFilter"));
    assert_eq!(h.state().ui.calendar_filter, crate::calendar_view::CalendarFilter::AllDay);
    h.state_mut().apply_prefs(saved);
    assert!(h.state().session.view.calendar_list);
    h.state_mut().execute("view.calendarList", json!({})).unwrap();
    assert!(!h.state().session.view.calendar_list);
}
