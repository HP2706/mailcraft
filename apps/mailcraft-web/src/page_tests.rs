// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::page::*;

const MAX_LINK: usize = 8192;

#[test]
fn only_web_mail_and_phone_links_are_opened() {
    for (ok, opened) in [
        ("https://example.org/a?b=1", "https://example.org/a?b=1"),
        ("http://example.org", "http://example.org/"),
        ("mailto:ada@example.org", "mailto:ada@example.org"),
        ("tel:+15550100", "tel:+15550100"),
    ] {
        assert_eq!(web_link(ok).as_deref(), Some(opened));
    }
    for bad in [
        "javascript:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "cid:logo@example.org",
        "https://",
        "http://[::1",
        "",
        "//example.org",
        "blob:https://x/y",
    ] {
        assert_eq!(web_link(bad), None, "{bad:?}");
    }
    assert_eq!(web_link(&format!("https://example.org/{}", "a".repeat(MAX_LINK))), None);
}

#[test]
fn a_web_link_opens_the_host_its_tip_shows() {
    // A full-width letter is mapped by the browser (ｅxample.org is example.org), never by the tip,
    // so the page opens the address as mailcraft-link writes it, the host the tip shows.
    for href in ["https://\u{ff45}xample.org/", "https://\u{2488}example.org/", "HTTPS://Example.ORG/a"] {
        let shown = mailcraft_link::WebLink::parse(href).map(mailcraft_link::WebLink::into_string);
        assert_eq!(web_link(href), shown, "{href:?}");
    }
    assert!(!web_link("https://\u{ff45}xample.org/").is_some_and(|u| u.contains("example.org")));
}

#[test]
fn a_sample_or_empty_start_is_a_look_around() {
    // AU2-V10: such a start never writes the mailbox kept in the browser.
    for q in ["?sample", "?empty", "?webgl&sample", "?empty&webgl", "?sample=1"] {
        assert!(is_ephemeral(q), "{q}");
    }
    for q in ["", "?", "?webgl", "?samples", "?x=sample", "?resample"] {
        assert!(!is_ephemeral(q), "{q}");
    }
}

/// Georgian is the one language whose face the browser build fetches; every other code, a
/// region-tagged `ka-GE` and the empty code included, fetches nothing.
#[test]
fn only_georgian_has_a_face_to_fetch() {
    assert_eq!(face_for("ka"), Some("NotoSansGeorgian-Regular.ttf"));
    for code in ["en", "de", "nl", "pseudo", "ka-GE", ""] {
        assert_eq!(face_for(code), None);
    }
}

/// A fetched face is capped at 1 MB, to the byte.
#[test]
fn a_fetched_face_is_capped_at_one_megabyte() {
    assert!(face_size_ok(35_300));
    assert!(face_size_ok(1_000_000));
    assert!(!face_size_ok(1_000_001));
}

#[test]
fn modern_sample_puts_the_all_day_absence_on_the_visible_calendar() {
    let now = 1_791_993_600;
    let today = mailcraft_time::DateTime::from_timestamp(now, 0).date;
    let mut mailbox = mailcraft_engine::sample::mailbox(now, 0);
    configure_calendar_sample(&mut mailbox, today);
    let primary = mailbox.default_calendar().unwrap();
    let calendar = mailbox.calendar(primary).unwrap();
    assert!(calendar.visible);
    let absence = mailbox.events.values().find(|event| event.title == "Out of Office").unwrap();
    assert!(absence.all_day && absence.calendar == primary);
    assert_eq!(absence.show_as, mailcraft_model::ShowAs::OutOfOffice);
    assert_eq!((absence.start.date, absence.end.date), (today, today.add_days(1)));
    let birthdays = mailbox.calendars.iter().find(|c| c.name == "Birthdays").unwrap();
    assert!(!birthdays.visible);
    assert!(mailbox.events.values().any(|e| e.calendar == birthdays.id && e.title == "Dev's birthday"));
}

#[test]
fn modern_sample_groups_toggle_real_local_calendar_events() {
    use mailcraft_engine::cmd::{calendar::occurrences, calendar_settings::calendar_groups};
    use mailcraft_time::{DateTime, Weekday};
    use serde_json::json;
    let now = 1_791_993_600;
    let today = DateTime::from_timestamp(now, 0).date;
    let friday = today.start_of_week(Weekday::Mon).add_days(4);
    let mut mailbox = mailcraft_engine::sample::mailbox(now, 0);
    configure_calendar_sample(&mut mailbox, today);
    let mut s = mailcraft_engine::Session::at(mailbox, now, 0);
    let primary = s.mailbox.default_calendar().unwrap();
    assert!(s.mailbox.calendar(primary).unwrap().can_edit());
    let social = s.mailbox.events.values().find(|e| e.title == "Studio team social").unwrap();
    assert_eq!((social.calendar, social.start.date, social.start.hour, social.end.hour), (primary, friday, 18, 23));
    let groups = calendar_groups(&s);
    assert_eq!(groups.iter().map(|g| g.title.as_str()).collect::<Vec<_>>(), ["My Calendars", "Other Calendars", "People's Calendars", "Groups"]);
    for group in groups.iter().skip(1) {
        assert!(!group.calendars.is_empty());
        for &id in &group.calendars {
            let calendar = s.mailbox.calendar(id).unwrap();
            assert!(calendar.origin.is_local() && !calendar.is_subscribed() && !calendar.visible);
            let event = s.mailbox.events.values().find(|e| e.calendar == id).unwrap().id;
            for show in [true, false] {
                s.run("calendar.showCalendar", &json!({"id":id, "value":show})).unwrap();
                assert_eq!(occurrences(&s, today, today).iter().any(|o| o.event == event), show, "{}:{id}", group.title);
            }
        }
    }
}
