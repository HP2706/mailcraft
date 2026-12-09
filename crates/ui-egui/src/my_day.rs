// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calendar agenda that opens beside Mail. The chosen day is independent of the full
//! calendar view; a new appointment starts as an unsaved form for that day.

use std::sync::Arc;

use egui::{Align, Layout, Sense, Ui, pos2, vec2};
use mailcraft_engine::Session;
use mailcraft_model::Occurrence;
use mailcraft_time::{Date, DateTime};
use serde_json::json;

use crate::date_picker::{Calendar, Picked};
use crate::theme::{Tokens, paint_clipped, regular, semibold};
use crate::{MailApp, dates, widgets};

/// Returns true when the agenda occupies the compact window's whole content area.
pub(crate) fn show(app: &mut MailApp, ui: &mut Ui) -> bool {
    if !app.ui.my_day_open {
        return false;
    }
    let narrow = ui.available_width() < 780.0;
    let t = Tokens::get(ui.ctx());
    let frame =
        egui::Frame::NONE.fill(t.panel).inner_margin(12).corner_radius(16).outer_margin(egui::Margin { left: 4, right: 7, top: 0, bottom: 7 });
    if narrow {
        egui::CentralPanel::default().frame(frame).show(ui, |ui| agenda(app, ui));
    } else {
        egui::Panel::right("my_day_pane").exact_size(282.0).show_separator_line(false).frame(frame).show(ui, |ui| agenda(app, ui));
    }
    narrow
}

fn control(app: &mut MailApp, ui: &mut Ui, icon: &str, name: &str, target: &'static str) -> bool {
    let resp = widgets::icon_button(ui, icon, name, 18.0, true);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    app.hit.add(target, 0, resp.rect);
    resp.clicked()
}

fn agenda(app: &mut MailApp, ui: &mut Ui) {
    app.hit.add("myDayPane", 0, ui.max_rect());
    let today = app.session.today();
    let mut day = app.my_day_date.unwrap_or(today);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tl!("My Day")).font(semibold(16.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if control(app, ui, "close", tl!("Close My Day"), "myDayClose") {
                let _ = app.run("ui.myDay", json!({"value": false}));
            }
            if control(app, ui, "plus", tl!("New Appointment"), "myDayNewEvent") {
                let start = DateTime::at_midnight(day).add_minutes(9 * 60);
                let _ = app.run("ui.openWindow", json!({"new": "appointment", "start": start.iso(), "end": start.add_minutes(30).iso()}));
            }
        });
    });
    ui.add_space(8.0);
    // The full calendar and every date field already agree on week start, keyboard navigation,
    // localisation and date bounds. Use that same month widget here.
    ui.vertical_centered(|ui| {
        let picker = Calendar {
            field: egui::Id::unique("my_day_calendar"),
            current: Some(day),
            today,
            week_start: app.session.prefs.week_start,
            offer_none: false,
            name: tl!("Choose a date"),
        };
        if let Some(Picked::Day(selected)) = picker.inline(ui) {
            day = selected;
        }
    });
    ui.add_space(8.0);
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(dates::weekday_month_day(day)).font(semibold(13.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if control(app, ui, "next", tl!("Next Day"), "myDayDateNext") {
                day = day.add_days(1);
            }
            if control(app, ui, "previous", tl!("Previous Day"), "myDayDatePrevious") {
                day = day.add_days(-1);
            }
        });
    });
    app.my_day_date = (day != today).then_some(day);
    let events = day_events(ui, &app.session, day);
    if events.is_empty() {
        ui.add_space(12.0);
        ui.weak(tl!("No events"));
    } else {
        egui::ScrollArea::vertical().id_salt(("my_day_entries", day)).show_rows(ui, 52.0, events.len(), |ui, range| {
            for index in range {
                if let Some(event) = events.get(index) {
                    event_row(app, ui, event);
                }
            }
        });
    }
}

/// Expanding recurring events is only needed again after the date, mailbox or its contents
/// change. Opening the agenda or hovering over a button mustn't walk the calendar every frame.
pub(crate) fn day_events(ui: &Ui, session: &Session, day: Date) -> Arc<[Occurrence]> {
    let key = ui.scope_id().with("day_occurrences");
    let version =
        (day, session.openings(), session.rev(), session.prefs.time_zone.clone(), session.offset_at(DateTime::at_midnight(day).civil_seconds()));
    type Snapshot = ((Date, u64, u64, String, i32), Arc<[Occurrence]>);
    if let Some((saved, rows)) = ui.data(|d| d.get_temp::<Snapshot>(key))
        && saved == version
    {
        return rows;
    }
    let rows: Arc<[Occurrence]> = mailcraft_engine::cmd::calendar::occurrences(session, day, day).into();
    ui.data_mut(|d| d.insert_temp(key, (version, Arc::clone(&rows))));
    rows
}

fn event_row(app: &mut MailApp, ui: &mut Ui, occurrence: &Occurrence) {
    let Some(event) = app.session.mailbox.event(occurrence.event) else { return };
    let t = Tokens::get(ui.ctx());
    let when = if event.all_day { tl!("All day").to_owned() } else { dates::clock(occurrence.start, app.session.prefs.twelve_hour) };
    let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    widgets::bg(ui, row, &resp, false, &t);
    app.hit.add("myDayEvent", event.id, row);
    let time_w = (row.width() * 0.3).min(74.0);
    paint_clipped(ui.painter(), pos2(row.left() + 4.0, row.top() + 18.0), (time_w - 8.0).max(0.0), &when, regular(12.0), t.text_dim);
    let left = row.left() + time_w + 6.0;
    if let Some(calendar) = app.session.mailbox.calendar(event.calendar) {
        let rgb = calendar.color;
        ui.painter().circle_filled(pos2(left, row.top() + 18.0), 3.0, egui::Color32::from_rgb(rgb.0, rgb.1, rgb.2));
    }
    let text_left = left + 10.0;
    let room = (row.right() - text_left - 4.0).max(0.0);
    paint_clipped(ui.painter(), pos2(text_left, row.top() + 18.0), room, &event.title, semibold(13.0), t.text);
    paint_clipped(ui.painter(), pos2(text_left, row.top() + 36.0), room, &event.location, regular(11.5), t.text_dim);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} · {when}", event.title)));
    let id = event.id;
    if resp.on_hover_text(&event.title).clicked() {
        let params = if event.recurrence.is_some() {
            json!({"event": id, "scope": "occurrence", "occurrence": occurrence.day.iso()})
        } else {
            json!({"event": id})
        };
        let _ = app.run("ui.openWindow", params);
    }
}

#[cfg(test)]
#[path = "my_day_tests.rs"]
mod tests;
