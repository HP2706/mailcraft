// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the browser shell decides from text alone: which addresses the page opens, and what the
//! page's own address asks for. Kept apart from `web.rs` so that it is tested on the host.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

/// The longest address the page opens.
const MAX_LINK: usize = 8192;

/// The address a followed link opens, or `None`: `http`, `https`, `mailto` and `tel` only, with a
/// host for a web address (`mailcraft_html::is_safe_url`), and never a `cid:` (a picture of the
/// message, nowhere to go). It is opened with `noopener,noreferrer`, so the page it brings up
/// has no handle on this one. A web address is opened as `mailcraft_link` writes it, the same
/// text the link's tip shows the host of, so the browser can't map the host to another one.
pub fn web_link(url: &str) -> Option<String> {
    let url = url.trim_matches(' ');
    if url.len() > MAX_LINK || !mailcraft_html::is_safe_url(url) || mailcraft_html::is_embedded(url) {
        return None;
    }
    let (scheme, rest) = url.split_once(':')?;
    match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" => mailcraft_link::WebLink::parse(url).map(mailcraft_link::WebLink::into_string),
        _ => Some(format!("{}:{}", scheme.to_ascii_lowercase(), mailcraft_link::encode_opaque(rest))),
    }
}

/// Whether the page's query (`?sample&webgl`) holds the flag `name`, as a whole parameter.
pub fn has_flag(query: &str, name: &str) -> bool {
    query.trim_start_matches('?').split('&').any(|p| p.split('=').next().is_some_and(|k| k == name))
}

/// Whether the page was started from a sample or an empty mailbox by its address
/// (`?sample`, `?empty`): a look around, which never touches the mailbox kept in the browser.
pub fn is_ephemeral(query: &str) -> bool {
    has_flag(query, "sample") || has_flag(query, "empty")
}

/// The file (next to `index.html`) of the face the browser build fetches when the interface is in
/// language `code`, for a script the bundled fonts lack and the browser build has no system face
/// for: Georgian only (#1010). `None`: the bundled fonts are enough, and nothing is fetched.
pub fn face_for(code: &str) -> Option<&'static str> {
    (code == "ka").then_some(GEORGIAN_FACE)
}

/// Noto Sans Georgian (`assets/fonts/`, copied next to `index.html` by Trunk).
pub const GEORGIAN_FACE: &str = "NotoSansGeorgian-Regular.ttf";

/// The most a fetched face may be: the Georgian face is 35 KB, so 1 MB leaves room and no more. A
/// server's answer larger than this is refused before it is checked as a font.
pub const FACE_MAX_BYTES: u64 = 1_000_000;

/// Whether a fetched face of `len` bytes is within [`FACE_MAX_BYTES`].
pub fn face_size_ok(len: u64) -> bool {
    len <= FACE_MAX_BYTES
}

/// Additional calendars for the modern browser demo, all local to its throwaway mailbox.
pub fn configure_calendar_sample(mailbox: &mut mailcraft_model::Mailbox, today: mailcraft_time::Date) {
    use mailcraft_model::{Calendar, Event, Rgb, ShowAs};
    let start = mailcraft_time::DateTime::at_midnight(today);
    let monday = mailcraft_time::DateTime::at_midnight(today.start_of_week(mailcraft_time::Weekday::Mon));
    let Some(primary) = mailbox.default_calendar() else { return };
    if let Some(calendar) = mailbox.calendars.iter_mut().find(|calendar| calendar.id == primary) {
        calendar.color = Rgb(245, 104, 13);
    }
    let _ = mailbox.add_event(Event {
        calendar: primary,
        title: "Out of Office".into(),
        all_day: true,
        start,
        end: start.add_days(1),
        show_as: ShowAs::OutOfOffice,
        ..Default::default()
    });
    for (day, first, last, title, place, show_as) in [
        (0, 14 * 60, 15 * 60 + 30, "Workshop preparation", "Studio meeting room", ShowAs::Busy),
        (4, 16 * 60, 18 * 60, "Team social setup", "The Lantern, entrance hall", ShowAs::Tentative),
        (4, 18 * 60, 23 * 60, "Studio team social", "The Lantern, upstairs dining room", ShowAs::Busy),
    ] {
        let day = monday.add_days(day);
        let _ = mailbox.add_event(Event {
            calendar: primary,
            title: title.into(),
            location: place.into(),
            start: day.add_minutes(first),
            end: day.add_minutes(last),
            show_as,
            ..Default::default()
        });
    }
    for (name, color) in [("Birthdays", Rgb(38, 193, 128)), ("United States holidays", Rgb(234, 185, 0))] {
        let id = mailbox.alloc_id();
        mailbox.calendars.push(Calendar { id, name: name.into(), color, visible: false, ..Default::default() });
        if name == "Birthdays" {
            if let Some(birthday) = mailbox.events.values_mut().find(|event| event.title == "Dev's birthday") {
                std::sync::Arc::make_mut(birthday).calendar = id;
            }
        } else if let Some(day) = mailcraft_time::Date::new(start.date.year, 1, 1) {
            let day = mailcraft_time::DateTime::at_midnight(day);
            let _ = mailbox.add_event(Event {
                calendar: id,
                title: "New Year's Day".into(),
                all_day: true,
                start: day,
                end: day.add_days(1),
                recurrence: Some(mailcraft_model::Recurrence::every(mailcraft_model::Freq::Yearly)),
                show_as: ShowAs::Free,
                ..Default::default()
            });
        }
    }
    for (group, calendar, color, title, hour) in [
        ("Other Calendars", "Studio bookings", Rgb(139, 120, 209), "Studio reserved", 16),
        ("People's Calendars", "Maya Okafor", Rgb(55, 169, 91), "Design office hours", 15),
        ("People's Calendars", "Priya Nair", Rgb(38, 155, 181), "Architecture review", 16),
        ("Groups", "Design team", Rgb(82, 166, 71), "Design feedback session", 15),
        ("Groups", "General", Rgb(64, 154, 216), "Company questions", 16),
        ("Groups", "Research", Rgb(71, 142, 70), "Research presentations", 17),
    ] {
        let id = mailbox.alloc_id();
        mailbox.calendars.push(Calendar { id, name: calendar.into(), group: group.into(), color, visible: false, ..Default::default() });
        let first = start.add_minutes(hour * 60);
        let _ = mailbox.add_event(Event { calendar: id, title: title.into(), start: first, end: first.add_minutes(60), ..Default::default() });
    }
}
