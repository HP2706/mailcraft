// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Outlook's list presentation of the current calendar range.
use super::*;

pub(super) fn reveal(ctx: &egui::Context, item: &Item) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("agenda-reveal"), occurrence_item(item)));
}

pub(super) fn show(app: &mut MailApp, ui: &mut Ui, from: Date, items: &[Item]) {
    let t = Tokens::get(ui.ctx());
    app.hit.add("calendarList", 0, ui.available_rect_before_wrap());
    egui::ScrollArea::vertical().id_salt(("calendar-agenda", from)).auto_shrink([false, false]).show(ui, |ui| {
        let mut previous_day = None;
        for item in items {
            let day = item.occ.start.date.max(from);
            if previous_day != Some(day) {
                let (heading, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
                if ui.is_rect_visible(heading) {
                    ui.painter().rect_filled(heading, 0.0, if t.dark && !t.high_contrast { Color32::from_gray(41) } else { t.group_header });
                    paint_clipped(
                        ui.painter(),
                        pos2(heading.left() + 16.0, heading.center().y),
                        heading.width() - 50.0,
                        &crate::dates::weekday_month_day_long(day),
                        semibold(12.0),
                        t.text_dim,
                    );
                    work_plan::pin(app, ui, heading, day, item.ev.calendar, t.icon);
                }
                previous_day = Some(day);
            }
            row(app, ui, item, items, &t);
        }
    });
}

fn row(app: &mut MailApp, ui: &mut Ui, item: &Item, items: &[Item], t: &Tokens) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
    let reveal = egui::Id::unique("agenda-reveal");
    if ui.ctx().data(|d| d.get_temp::<SelectedEvent>(reveal)) == Some(occurrence_item(item)) {
        ui.scroll_to_rect(row, None);
        ui.ctx().data_mut(|d| d.remove::<SelectedEvent>(reveal));
    }
    if !ui.is_rect_visible(row) {
        return;
    }
    let (invited, answer) = invitation(app, &item.ev);
    let rsvp_width = if invited && row.width() > 350.0 { 90.0 } else { 0.0 };
    let body = Rect::from_min_max(row.min, pos2(row.right() - rsvp_width, row.bottom()));
    let response = ui.interact(body, ui.scope_id().with(("agenda-event", item.ev.id, item.occ.day)), Sense::click());
    ui.painter().rect_filled(row, 0.0, if t.dark && !t.high_contrast { Color32::from_gray(30) } else { t.surface });
    crate::widgets::bg(ui, row, &response, is_selected(app, item), t);
    let p = ui.painter();
    let tile = Rect::from_center_size(pos2(row.left() + 35.0, row.center().y), vec2(36.0, 38.0));
    p.rect_filled(tile, 5.0, t.surface);
    let day = item.occ.start.date;
    p.text(pos2(tile.center().x, tile.top() + 4.0), Align2::CENTER_TOP, crate::dates::month_short(day.month), medium(10.0), t.text_dim);
    p.text(pos2(tile.center().x, tile.bottom() - 3.0), Align2::CENTER_BOTTOM, day.day.to_string(), semibold(16.0), t.text);
    let x = tile.right() + 4.0;
    let details = (row.left() + row.width() * 0.52).min(body.right() - 70.0);
    p.circle_filled(pos2(x, row.center().y), 3.0, item.edge);
    paint_clipped(p, pos2(x + 6.0, row.center().y), (details - x - 14.0).max(0.0), item.title(), semibold(13.0), t.text);
    let time = if item.ev.all_day { tl!("All day").to_owned() } else { item.times(app.session.prefs.twelve_hour) };
    let label_width = (body.right() - details - 10.0).max(0.0);
    let has_location = !item.ev.location.is_empty() && !item.free_busy;
    let y = if has_location { row.center().y - 9.0 } else { row.center().y };
    paint_clipped(p, pos2(details, y), label_width, &time, regular(12.0), t.text);
    if has_location {
        paint_clipped(p, pos2(details, y + 18.0), label_width, &item.ev.location, regular(12.0), t.text_dim);
    }
    p.hline(row.x_range(), row.bottom(), Stroke::new(1.0, t.border));
    app.hit.add("event", item.ev.id, body);
    occurrence_hit(&mut app.hit, item, body);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} · {time}", item.title())));
    event_input(app, response, item, items, false);
    if rsvp_width > 0.0 {
        let pill = Rect::from_center_size(pos2(row.right() - 47.0, row.center().y), vec2(80.0, 26.0));
        let label = match answer {
            Some(reply) if reply != Reply::None => tl!(reply.label()),
            _ => tl!("RSVP"),
        };
        let response = ui.put(pill, egui::Button::new(label).corner_radius(13.0));
        egui::Popup::menu(&response).show(|ui| {
            responses(app, ui, item.ev.id, answer);
        });
    }
}

pub(super) fn responses(app: &mut MailApp, ui: &mut Ui, id: Id, answer: Option<Reply>) {
    scoped_responses(app, ui, json!({"id":id}), answer);
}

pub(crate) fn scoped_responses(app: &mut MailApp, ui: &mut Ui, mut params: serde_json::Value, answer: Option<Reply>) {
    for (name, value, reply) in
        [("Accept", "accepted", Reply::Accepted), ("Tentative", "tentative", Reply::Tentative), ("Decline", "declined", Reply::Declined)]
    {
        // The menu names its own event, including when a different window has the calendar selection.
        if crate::widgets::checked_menu_button(ui, tl!(name), answer == Some(reply), true).clicked() {
            params["response"] = json!(value);
            let _ = app.run("calendar.respond", params);
            ui.close();
            break;
        }
    }
}
