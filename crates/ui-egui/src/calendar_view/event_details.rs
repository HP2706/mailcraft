// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The event summary opened by a primary click in the modern calendar.
use super::*;

pub(super) fn show(app: &mut MailApp, response: &Response, item: &Item) -> bool {
    let key = response.id.with("event-details");
    let single = response.clicked() && !opens(response) && response.ctx.input(|i| i.modifiers.is_none());
    if single {
        egui::Popup::open_id(&response.ctx, key);
    }
    if !egui::Popup::is_id_open(&response.ctx, key) {
        return false;
    }
    if opens(response) || !is_selected(app, item) || response.drag_started() {
        egui::Popup::close_id(&response.ctx, key);
        return false;
    }
    let t = Tokens::get(&response.ctx);
    let frame = egui::Frame::NONE.fill(t.menu).stroke(Stroke::new(1.0, t.border_strong)).corner_radius(10).inner_margin(14);
    egui::Popup::from_response(response)
        .id(key)
        .align(egui::RectAlign::RIGHT)
        .open_memory(None)
        .gap(6.0)
        .frame(frame)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let width = (ui.ctx().content_rect().width() - 40.0).clamp(160.0, 300.0);
            ui.set_width(width);
            let ev = &item.ev;
            ui.horizontal(|ui| {
                if let Some(calendar) = app.session.mailbox.calendar(ev.calendar) {
                    ui.label(egui::RichText::new(calendar_label(&app.session, calendar)).font(regular(12.0)).color(t.text_dim));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close = crate::widgets::icon_button(ui, "close", tl!("Close"), 16.0, true);
                    if close.clicked() {
                        ui.close();
                    }
                    if !item.free_busy {
                        let edit = crate::widgets::icon_button(ui, "edit", tl!("Open"), 16.0, true);
                        app.hit.add("eventDetailsOpen", ev.id, edit.rect);
                        if edit.clicked() {
                            open_event(app, item);
                            ui.close();
                        }
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(egui::RichText::new(item.title()).font(semibold(18.0)).color(t.text));
            ui.add_space(5.0);
            detail(ui, "calendar", &when_label(item, app.session.prefs.twelve_hour), &t);
            if !item.free_busy {
                if !ev.location.trim().is_empty() {
                    detail(ui, "location", clip_text(&ev.location, 200), &t);
                }
                if let Some(person) = &ev.organizer {
                    detail(ui, "people", clip_text(person.display(), 200), &t);
                }
                if let Some(url) = ev.join_link().and_then(mailcraft_model::OnlineMeeting::clean_link) {
                    if ui.button(tl!("Join meeting")).on_hover_text(url.as_str()).clicked() {
                        let _ = app.run("ui.joinMeeting", json!({"event": ev.id}));
                        ui.close();
                    }
                }
                let (invited, answer) = invitation(app, ev);
                if invited {
                    ui.menu_button(tl!("RSVP"), |ui| agenda::responses(app, ui, ev.id, answer));
                }
            }
            app.hit.add("eventDetails", ev.id, ui.min_rect());
        });
    true
}

fn detail(ui: &mut Ui, icon: &str, label: &str, t: &Tokens) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(16.0, 22.0), Sense::hover());
        icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(15.0, 15.0)), icon, t.icon, t.icon);
        ui.label(egui::RichText::new(label).font(regular(13.0)).color(t.text));
    });
}
