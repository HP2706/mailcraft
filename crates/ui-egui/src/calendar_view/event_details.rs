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
    let face = if t.dark && !t.high_contrast { Color32::from_gray(30) } else { t.surface };
    let frame = egui::Frame::NONE.fill(face).stroke(Stroke::new(1.0, t.border_strong)).corner_radius(18).inner_margin(15);
    let popup = egui::Popup::from_response(response)
        .id(key)
        .align(egui::RectAlign::RIGHT)
        .open_memory(None)
        .gap(10.0)
        .frame(frame)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let ev = &item.ev;
            ui.set_width((ui.ctx().content_rect().width() - 42.0).clamp(140.0, 348.0));
            ui.spacing_mut().item_spacing.y = 5.0;
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(vec2(29.0, 28.0), Sense::hover());
                let color = if item.ev.show_as == ShowAs::OutOfOffice && t.dark && !t.high_contrast {
                    card_look(item, &t, false, true).edge
                } else {
                    item.color
                };
                let swatch = Rect::from_center_size(dot.left_center() + vec2(10.0, 0.0), vec2(19.0, 19.0));
                ui.painter().rect_filled(swatch, 8, color);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let open = crate::widgets::icon_button(ui, "popOut", tl!("Open event"), 17.0, !item.free_busy);
                    open.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !item.free_busy, tl!("Open event")));
                    if !item.free_busy && open.clicked() {
                        open_event(app, item);
                        ui.close();
                    }
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(item.title()).font(crate::theme::medium(19.0)).color(t.text));
                    });
                });
            });
            let (start, end) = (item.occ.start, item.occ.end);
            let last = item.last_day();
            let date = if last == start.date {
                crate::dates::long(start.date)
            } else {
                format!("{} – {}", crate::dates::long(start.date), crate::dates::long(last))
            };
            let time = if ev.all_day {
                tl!("All day event").to_owned()
            } else {
                let twelve = app.session.prefs.twelve_hour;
                format!("{} – {}", crate::dates::clock(start, twelve), crate::dates::clock(end, twelve))
            };
            detail(ui, "", &date, &t);
            detail(ui, "clock", &time, &t);
            if !item.free_busy {
                egui::ScrollArea::vertical().max_height((ui.ctx().content_rect().height() - 160.0).max(110.0)).show(ui, |ui| {
                    if !ev.location.trim().is_empty() {
                        detail(ui, "location", clip_text(&ev.location, 200), &t);
                    }
                    if let Some(person) = &ev.organizer {
                        detail(ui, "people", clip_text(person.display(), 200), &t);
                    }
                    if let Some(url) = ev.join_link().and_then(mailcraft_model::OnlineMeeting::clean_link)
                        && ui.button(tl!("Join meeting")).on_hover_text(url.as_str()).clicked()
                    {
                        let _ = app.run("ui.joinMeeting", json!({"event": ev.id}));
                        ui.close();
                    }
                    ui.separator();
                    let (invited, answer) = invitation(app, ev);
                    if invited {
                        ui.horizontal(|ui| {
                            ui.add_space(36.0);
                            let answered = answer.filter(|reply| *reply != Reply::None);
                            if let Some(reply) = answered {
                                ui.label(tl!(reply.label()));
                            }
                            let rsvp = pill(ui, &t, if answered.is_some() { tl!("Edit RSVP") } else { tl!("RSVP") }, true, false);
                            egui::Popup::menu(&rsvp).show(|ui| agenda::responses(app, ui, ev.id, answer));
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.add_space(32.0);
                            let writable = !read_only(app, ev.calendar);
                            let edit = pill(ui, &t, tl!("Edit Event"), writable, true);
                            app.hit.add("eventDetailsOpen", ev.id, edit.rect);
                            if writable && edit.clicked() {
                                open_event(app, item);
                                ui.close();
                            }
                            let delete = pill(ui, &t, tl!("Delete Event"), writable, false);
                            if writable && delete.clicked() {
                                let _ = app.run("calendar.delete", json!({"id":ev.id}));
                                ui.close();
                            }
                        });
                    }
                    if !ev.description.trim().is_empty() {
                        ui.separator();
                        detail(ui, "alignLeft", clip_text(ev.description.trim(), 400), &t);
                    }
                    if !ev.attendees.is_empty() {
                        invitees(ui, ev);
                    }
                });
            }
            app.hit.add("eventDetails", ev.id, ui.min_rect());
        });
    if let Some(popup) = popup {
        let card = popup.response.rect;
        let anchor = response.interact_rect;
        // The card can flip sides near the edge of the window. Point back at the
        // visible part of the selected occurrence, keeping the arrow off the radius.
        let side = if card.left() >= anchor.right() {
            1.0
        } else if card.right() <= anchor.left() {
            -1.0
        } else {
            0.0
        };
        if side != 0.0 && card.height() > 48.0 {
            let x = if side > 0.0 { card.left() } else { card.right() };
            let y = anchor.center().y.clamp(card.top() + 24.0, card.bottom() - 24.0);
            let top = pos2(x + side, y - 9.0);
            let tip = pos2(x - 9.0 * side, y);
            let bottom = pos2(x + side, y + 9.0);
            let painter = response.ctx.layer_painter(popup.response.layer_id);
            painter.add(Shape::convex_polygon(vec![top, tip, bottom], face, Stroke::NONE));
            painter.add(Shape::line(vec![top, tip, bottom], Stroke::new(1.0, t.border_strong)));
        }
    }
    true
}

fn pill(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, primary: bool) -> Response {
    let (fill, ink, stroke) = if primary { (t.accent, t.on_accent, Stroke::NONE) } else { (t.surface, t.accent_text, Stroke::new(1.0, t.border)) };
    let width = text_w(ui, label, semibold(13.0)) + 24.0;
    let button = egui::Button::new(egui::RichText::new(label).font(semibold(13.0)).color(ink))
        .corner_radius(16)
        .min_size(vec2(width, 31.0))
        .fill(fill)
        .stroke(stroke);
    ui.add_enabled(enabled, button)
}

fn detail(ui: &mut Ui, icon: &str, label: &str, t: &Tokens) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(29.0, 19.0), Sense::hover());
        if !icon.is_empty() {
            icons::paint(ui.painter(), Rect::from_center_size(r.left_center() + vec2(10.0, 0.0), vec2(15.0, 15.0)), icon, t.icon, t.icon);
        }
        ui.label(egui::RichText::new(label).font(regular(13.0)).color(t.text));
    });
}

fn invitees(ui: &mut Ui, ev: &Event) {
    ui.separator();
    ui.indent(("event-attendance", ev.id), |ui| {
        let expanded_id = ui.scope_id().with(("show-invitees", ev.id));
        let expanded = ui.data(|data| data.get_temp::<bool>(expanded_id).unwrap_or(false));
        for reply in [Reply::Accepted, Reply::Tentative, Reply::Declined, Reply::None] {
            let people: Vec<_> = ev.attendees.iter().filter(|person| person.response == reply).collect();
            if people.is_empty() {
                continue;
            }
            ui.label(format!("{} · {}", people.len(), tl!(reply.label())));
            if expanded {
                for person in people.iter().take(100) {
                    ui.label(clip_text(person.address.display(), 120));
                }
            } else {
                ui.horizontal(|ui| {
                    for person in people.iter().take(6) {
                        let (rect, hover) = ui.allocate_exact_size(vec2(36.0, 38.0), Sense::hover());
                        crate::widgets::avatar(ui, rect.center(), 17.0, &person.address);
                        hover.on_hover_text(person.address.display());
                    }
                });
            }
        }
        let count = ev.attendees.len();
        let label = if expanded { tl!("Show less").to_owned() } else { tln!(count, "See {n} invitee", "See all {n} invitees") };
        if ui.link(label).clicked() {
            ui.data_mut(|data| data.insert_temp(expanded_id, !expanded));
        }
    });
}
