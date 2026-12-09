// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Mac event editor presents the existing event draft beside a one-day calendar.
use super::*;
use egui::{Align, Align2, Color32, Layout, Rect, RichText, Sense, Stroke, pos2};

fn icon(ui: &mut Ui, name: &str, size: f32, ink: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    if name == "quotes" {
        ui.painter().text(r.center(), Align2::CENTER_CENTER, "”", crate::theme::regular(19.0), ink);
    } else {
        crate::icons::paint(ui.painter(), r, name, ink, ink);
    }
}

pub(super) fn toolbar(
    ui: &mut Ui,
    hit: &mut crate::control::HitMap,
    items: &[bar::Item],
    menu: &mut dyn FnMut(&mut Ui, &'static str),
) -> Option<&'static str> {
    let t = Tokens::get(ui.ctx());
    let mut action = None;
    let mut overflow = Vec::new();
    let mut visible = Vec::new();
    let primary = items.iter().find(|i| i.primary).expect("an event has a Save or Send action");
    let discard =
        bar::Item { key: "discard", icon: "delete", label: tl!("Discard").into(), tip: tl!("Discard").into(), primary: false, ..primary.clone() };
    let options = bar::Item {
        key: "responseOptions",
        icon: "responseOptions",
        label: tl!("Attendee Options").into(),
        tip: tl!("Attendee Options").into(),
        on: items.iter().any(|i| i.key == "responseOptions"),
        menu: true,
        primary: false,
        ..primary.clone()
    };
    let ordered = [
        Some(primary),
        Some(&discard),
        items.iter().find(|i| i.key == "showAs"),
        items.iter().find(|i| i.key == "reminder"),
        items.iter().find(|i| i.key == "private"),
        Some(&options),
    ];
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
    let mut x = band.left() + 8.0;
    for item in ordered.into_iter().flatten() {
        let label = match item.key {
            "save" => tl!("Save").to_string(),
            "private" => tl!("Mark as Private").to_string(),
            _ => item.label.clone(),
        };
        let w = ui.painter().layout_no_wrap(label.clone(), crate::theme::regular(13.0), t.text).size().x + 42.0;
        if x + w > band.right() - 42.0 {
            overflow.push(item);
            continue;
        }
        let r = Rect::from_min_size(pos2(x, band.center().y - 15.0), vec2(w, 30.0));
        let resp = ui.interact(r, ui.scope_id().with(("eventAction", item.key)), if item.on { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, item.on, &label));
        hit.add("windowBar", bar::hit_id(kit::window(), item.key), r);
        if item.primary || item.checked || resp.hovered() && item.on {
            let primary = if t.dark && !t.high_contrast { Color32::from_gray(35) } else { t.input };
            ui.painter().rect_filled(r, 15.0, if item.primary { primary } else { t.hover });
        }
        let ink = if item.on { t.text } else { t.text_disabled };
        let glyph = Rect::from_center_size(pos2(x + 18.0, r.center().y), vec2(17.0, 17.0));
        if item.key == "showAs" {
            ui.painter().circle_filled(glyph.center(), 8.0, t.orange);
        } else {
            crate::icons::paint(ui.painter(), glyph, item.icon, ink, ink);
        }
        ui.painter().text(pos2(x + 32.0, r.center().y), Align2::LEFT_CENTER, &label, crate::theme::regular(13.0), ink);
        if item.menu && item.on {
            egui::Popup::menu(&resp).show(|ui| menu(ui, item.key));
        } else if item.on && resp.clicked() {
            action = Some(item.key);
        }
        resp.on_hover_text(&item.tip);
        visible.push(item.key);
        x += w + 1.0;
    }
    overflow.extend(
        items.iter().filter(|i| !visible.contains(&i.key) && i.key != "responseOptions" && !ordered.into_iter().flatten().any(|o| o.key == i.key)),
    );
    let more = Rect::from_min_size(pos2(x.min(band.right() - 36.0), band.center().y - 15.0), vec2(34.0, 30.0));
    let resp = ui.interact(more, ui.scope_id().with("editorMore"), Sense::click());
    hit.add("windowBar", bar::hit_id(kit::window(), "more"), more);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("More options")));
    crate::icons::paint(ui.painter(), more.shrink(8.0), "more", t.icon, t.icon);
    egui::Popup::menu(&resp).show(|ui| {
        for item in &overflow {
            ui.add_enabled_ui(item.on, |ui| {
                if item.menu {
                    ui.menu_button(&item.tip, |ui| menu(ui, item.key));
                } else if ui.button(&item.tip).clicked() {
                    action = Some(item.key);
                    ui.close();
                }
            });
        }
    });
    action
}

fn editor_tokens(ui: &Ui) -> Tokens {
    let app = Tokens::get(ui.ctx());
    if app.dark == ui.visuals().dark_mode {
        app
    } else if ui.visuals().dark_mode {
        Tokens::dark()
    } else {
        Tokens::light()
    }
}

fn form_row(ui: &mut Ui, symbol: &str, height: f32, mut content: impl FnMut(&mut Ui)) {
    let t = editor_tokens(ui);
    ui.horizontal(|ui| {
        ui.set_min_height(height);
        icon(ui, symbol, 17.0, t.icon);
        ui.add_space(11.0);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::left_to_right(Align::Center), |ui| content(ui));
    });
}
fn notes(ui: &mut Ui, app: &MailApp, description: &mut String, height: f32) {
    let t = editor_tokens(ui);
    let id = kit::field_id("description");
    ui.horizontal_wrapped(|ui| {
        ui.set_min_height(39.0);
        ui.spacing_mut().item_spacing.x = 6.0;
        if ui.add(egui::Button::new("↶").frame(false)).on_hover_text(tl!("Undo")).clicked() {
            ui.memory_mut(|m| m.request_focus(id));
            ui.input_mut(|i| {
                i.events.push(egui::Event::Key {
                    key: egui::Key::Z,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND,
                })
            });
        }
        if ui.add_enabled(app.services.clipboard.is_some(), egui::Button::new("▤").frame(false)).on_hover_text(tl!("Paste")).clicked() {
            crate::text_menu::paste_into_text(ui.ctx(), id);
        }
        ui.separator();
        let explanation = tl!("Event descriptions use plain text.");
        ui.add_enabled(false, egui::Button::new(tl!("Body")).min_size(vec2(82.0, 24.0))).on_disabled_hover_text(explanation);
        ui.add_enabled(false, egui::Button::new("12")).on_disabled_hover_text(explanation);
        for (glyph, label) in [
            ("fontColor", tl!("Font Color")),
            ("highlight", tl!("Highlight")),
            ("bold", tl!("Bold")),
            ("italic", tl!("Italic")),
            ("underline", tl!("Underline")),
        ] {
            let (r, resp) = ui.allocate_exact_size(vec2(22.0, 23.0), Sense::hover());
            crate::icons::paint(ui.painter(), r.shrink(4.0), glyph, t.text_disabled, t.text_disabled);
            resp.on_hover_text(format!("{label} · {explanation}"));
        }
    });
    let height = height.clamp(100.0, 720.0);
    let response = ui.add_sized(vec2(ui.available_width(), height), egui::TextEdit::multiline(description).id(id).frame(egui::Frame::NONE));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Description")));
    crate::text_menu::field(response);
}
fn switch_width(ui: &Ui, label: &str) -> f32 {
    let text = ui.painter().layout_no_wrap(label.to_string(), crate::theme::regular(13.0), ui.visuals().text_color());
    text.size().x.ceil() + 52.0
}

fn switch(ui: &mut Ui, label: &str, on: bool) -> bool {
    let width = switch_width(ui, label);
    ui.allocate_ui_with_layout(vec2(width, 28.0), Layout::left_to_right(Align::Center), |ui| {
        ui.set_width(width);
        crate::backstage::settings::switch(ui, label, on)
    })
    .inner
}

fn start_date(ui: &mut Ui, pass: &mut Pass, text: &mut String) -> bool {
    let key = "start_date";
    let id = kit::field_id(key);
    let was = text.clone();
    if ui.memory(|m| m.has_focus(id)) || Date::parse_iso(text).is_none() {
        pass.date_text(ui, key, text, true);
    } else {
        let mut localized = Date::parse_iso(text).map(crate::dates::numeric).unwrap_or_default();
        let resp =
            ui.add(egui::TextEdit::singleline(&mut localized).id(id).frame(egui::Frame::NONE).font(crate::theme::regular(14.5)).desired_width(77.0));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Start date")));
        pass.field(&resp);
    }
    pass.calendar(ui, key, text, true);
    *text != was
}

fn text_line(ui: &mut Ui, pass: &mut Pass, key: &str, text: &mut String, hint: &str) {
    let edit = ui.add(
        egui::TextEdit::singleline(text)
            .id(kit::field_id(key))
            .desired_width(ui.available_width())
            .font(crate::theme::regular(15.0))
            .frame(egui::Frame::NONE)
            .hint_text(hint),
    );
    let edit = crate::text_menu::field(edit);
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, hint));
    pass.field(&edit);
    let t = editor_tokens(ui);
    ui.painter().hline(edit.rect.x_range(), edit.rect.bottom(), Stroke::new(1.0, if edit.has_focus() { t.accent } else { t.border }));
}

impl EventForm {
    pub(super) fn attendee_window(
        &mut self,
        app: &mut MailApp,
        ui: &mut Ui,
        pass: &mut Pass,
        event: &mailcraft_model::Event,
        answer: Option<mailcraft_model::Response>,
    ) -> Verdict {
        let answered = answer.filter(|reply| *reply != mailcraft_model::Response::None);
        let mut close = false;
        ui.horizontal(|ui| {
            ui.set_min_height(52.0);
            ui.add_space(8.0);
            let rsvp = ui.add(egui::Button::new(if answered.is_some() { tl!("Edit RSVP") } else { tl!("RSVP") }).corner_radius(15.0));
            app.hit.add("windowBar", bar::hit_id(kit::window(), "rsvp"), rsvp.rect);
            egui::Popup::menu(&rsvp).show(|ui| {
                crate::calendar_view::scoped_responses(app, ui, self.scoped(json!({"id":event.id})), answer);
            });
            if let Some(reply) = answered {
                ui.label(tl!(reply.label()));
            }
            if event.join_link().is_some() && ui.button(tl!("Join")).clicked() {
                let _ = app.run("ui.joinMeeting", json!({"event":event.id}));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                close = ui.button(tl!("Close")).clicked();
            });
        });
        if close {
            return Verdict::Close;
        }
        egui::Frame::NONE.inner_margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 8 }).show(ui, |ui| {
            self.modern_fields(app, ui, pass, 0.0, Some(event));
        });
        Verdict::Stay
    }

    fn invitation_details(&self, ui: &mut Ui, event: &mailcraft_model::Event, twelve: bool) {
        form_row(ui, "quotes", 41.0, |ui| {
            ui.label(RichText::new(&event.title).size(20.0).strong());
        });
        if let Some(who) = &event.organizer {
            form_row(ui, "contact", 42.0, |ui| {
                ui.label(format!("{} · {}", tl!("Organizer"), who.display()));
            });
        }
        let mut when = crate::dates::weekday_month_day_long(self.shown_day());
        if self.all_day {
            when.push_str(&format!(" · {}", tl!("All day")));
            if let Some(end) = self.end()
                && end.date > self.shown_day()
            {
                when.push_str(&format!(" – {}", crate::dates::weekday_month_day_long(end.date)));
            }
        } else if let Some((start, end)) = self.span() {
            let end_day = if start.date == end.date { String::new() } else { format!("{} ", crate::dates::weekday_month_day_long(end.date)) };
            when.push_str(&format!(" · {} – {end_day}{}", crate::dates::clock(start, twelve), crate::dates::clock(end, twelve)));
        }
        form_row(ui, "calendar", 42.0, |ui| {
            ui.label(&when);
        });
        if let Some(repeat) = self.recurrence_line(twelve) {
            form_row(ui, "recurrence", 38.0, |ui| {
                ui.label(&repeat);
            });
        }
        if !event.location.is_empty() {
            form_row(ui, "location", 42.0, |ui| {
                ui.label(&event.location);
            });
        }
        if !event.attendees.is_empty() {
            let names = event.attendees.iter().map(|a| a.address.display()).collect::<Vec<_>>().join(", ");
            form_row(ui, "people", 42.0, |ui| {
                ui.label(&names);
            });
        }
        if !self.description.is_empty() {
            ui.separator();
            ui.add_space(10.0);
            ui.label(&self.description);
        }
    }

    pub(super) fn modern_fields(
        &mut self,
        app: &mut MailApp,
        ui: &mut Ui,
        pass: &mut Pass,
        below: f32,
        attending: Option<&mailcraft_model::Event>,
    ) -> Option<&'static str> {
        let t = pass.t;
        let size = ui.available_size();
        let width = size.x.max(140.0);
        let room_on_screen = ui.ctx().content_rect().bottom() - ui.cursor().min.y - 12.0;
        let height = (size.y - below).min(room_on_screen).max(160.0);
        let side = if width >= 760.0 { (width * 0.30).clamp(236.0, 300.0) } else { 0.0 };
        let left = width - if side > 0.0 { side + 8.0 } else { 0.0 };
        let mut asked = None;
        let origin = ui.cursor().min;
        app.hit.add("eventEditor", kit::window(), Rect::from_min_size(origin, vec2(left, height)));
        if side > 0.0 {
            app.hit.add("eventSchedulePreview", kit::window(), Rect::from_min_size(origin + vec2(left + 8.0, 0.0), vec2(side, height)));
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            let panel = |ui: &Ui| {
                egui::Frame::NONE
                    .fill(if ui.visuals().dark_mode { Color32::from_gray(31) } else { Color32::WHITE })
                    .corner_radius(14)
                    .inner_margin(egui::Margin::symmetric(16, 12))
            };
            ui.allocate_ui_with_layout(vec2(left, height), Layout::top_down(Align::Min), |ui| {
                let background_key = ui.scope_id().with("event_editor_dark_background");
                let dark = ui.ctx().data(|d| d.get_temp::<bool>(background_key)).unwrap_or(t.dark);
                if dark != t.dark {
                    *ui.visuals_mut() = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
                }
                pass.t = editor_tokens(ui);
                panel(ui).show(ui, |ui| {
                    ui.set_width((left - 32.0).max(100.0));
                    ui.set_height((height - 24.0).max(180.0));
                    egui::ScrollArea::vertical().id_salt("modern-event-fields").auto_shrink([false, false]).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
                        ui.style_mut().text_styles.insert(egui::TextStyle::Body, crate::theme::regular(14.5));
                        ui.style_mut().text_styles.insert(egui::TextStyle::Button, crate::theme::regular(13.5));
                        let calendar = app.session.mailbox.calendar(self.calendar);
                        let colour = calendar.map_or(t.orange, |c| c32(c.shown_color()));
                        let account = app
                            .session
                            .mailbox
                            .account_row(self.category_account(&app.session))
                            .or_else(|| app.session.mailbox.default_account_row());
                        let name = account
                            .as_ref()
                            .map(|a| a.address_or_name())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| calendar.map_or(tl!("Calendar"), |c| &c.name));
                        ui.horizontal(|ui| {
                            ui.set_min_height(42.0);
                            let (r, _) = ui.allocate_exact_size(vec2(17.0, 16.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 8.0, colour);
                            ui.add_space(10.0);
                            if self.id.is_none() {
                                ui.menu_button(name, |ui| {
                                    for c in app.session.mailbox.calendars.iter().filter(|c| c.can_edit()) {
                                        if ui.selectable_label(c.id == self.calendar, crate::calendar_view::calendar_label(&app.session, c)).clicked()
                                        {
                                            self.calendar = c.id;
                                            ui.close();
                                        }
                                    }
                                });
                            } else {
                                ui.label(name);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let label = if dark { tl!("View with a light background") } else { tl!("View with a dark background") };
                                let (r, button) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                crate::icons::paint(ui.painter(), r.shrink(5.0), if dark { "sun" } else { "moon" }, pass.t.icon, pass.t.icon);
                                button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                                app.hit.add("eventEditorBackground", kit::window(), r);
                                if button.on_hover_text(label).clicked() {
                                    ui.ctx().data_mut(|d| d.insert_temp(background_key, !dark));
                                }
                            });
                        });
                        if let Some(event) = attending {
                            self.invitation_details(ui, event, pass.twelve);
                            return;
                        }
                        form_row(ui, "quotes", 41.0, |ui| text_line(ui, pass, "title", &mut self.title, tl!("New Event")));
                        let opt_key = ui.scope_id().with("optional-attendees");
                        let mut optional = ui.ctx().data(|d| d.get_temp::<bool>(opt_key)).unwrap_or(!self.optional.is_empty());
                        form_row(ui, "contact", 45.0, |ui| {
                            let w = (ui.available_width() - 68.0).max(72.0);
                            ui.add_enabled_ui(!self.guest, |ui| {
                                ui.allocate_ui_with_layout(vec2(w, 26.0), Layout::top_down(Align::Min), |ui| {
                                    attendee_line(ui, pass, &app.session, "required", &mut self.required, tl!("Add required people"), true)
                                });
                                if ui.small_button(tl!("Optional")).clicked() {
                                    optional = !optional;
                                }
                            });
                        });
                        ui.ctx().data_mut(|d| d.insert_temp(opt_key, optional));
                        if optional {
                            form_row(ui, "contact", 38.0, |ui| {
                                ui.add_enabled_ui(!self.guest, |ui| {
                                    attendee_line(ui, pass, &app.session, "optional", &mut self.optional, tl!("Add optional people"), true)
                                });
                            });
                        }
                        if !self.required.trim().is_empty() || !self.optional.trim().is_empty() {
                            self.meeting = true;
                        }
                        let extra = ui.scope_id().with("end-date-controls");
                        let expanded = ui.ctx().data(|d| d.get_temp::<bool>(extra)).unwrap_or(false);
                        form_row(ui, "time", 49.0, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if start_date(ui, pass, &mut self.start_date) {
                                    self.start_moved(pass.twelve);
                                }
                                if !self.all_day {
                                    ui.label(tl!("from"));
                                    if pass.time(ui, "start_time", &mut self.start_time, true, None) {
                                        self.start_moved(pass.twelve);
                                    }
                                    ui.label(tl!("to"));
                                    if pass.time(ui, "end_time", &mut self.end_time, true, None) {
                                        self.end_moved();
                                    }
                                }
                                if switch(ui, tl!("All day"), self.all_day) {
                                    self.set_all_day(!self.all_day, app.session.prefs.default_reminder, pass.twelve);
                                }
                                let (r, globe) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                                crate::icons::paint(ui.painter(), r.shrink(5.0), "timeZones", pass.t.icon, pass.t.icon);
                                let globe = globe.on_hover_text(tl!("Time zones"));
                                globe.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Time zones")));
                                egui::Popup::menu(&globe).show(|ui| {
                                    let mut zones = self.zones;
                                    if ui.checkbox(&mut zones, tl!("Time zones")).changed() {
                                        self.set_zones(zones);
                                    }
                                    let mut more = expanded;
                                    if ui.checkbox(&mut more, tl!("End date")).changed() {
                                        ui.ctx().data_mut(|d| d.insert_temp(extra, more));
                                    }
                                });
                            });
                        });
                        if expanded || self.end_date != self.start_date || self.zones {
                            form_row(ui, "calendar", 36.0, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(tl!("End"));
                                    if pass.date(ui, "end_date", &mut self.end_date, true) {
                                        self.end_moved();
                                    }
                                    if self.zones && !self.all_day {
                                        self.zone_list(ui, &app.session, false);
                                        self.zone_list(ui, &app.session, true);
                                    }
                                });
                            });
                        }
                        form_row(ui, "recurrence", 43.0, |ui| {
                            if ui
                                .add_enabled(
                                    !self.guest && !matches!(self.scope, Some(Scope::One(_))),
                                    egui::Button::new(self.recurrence_line(pass.twelve).unwrap_or_else(|| tl!("Does not repeat").into()))
                                        .frame(false),
                                )
                                .clicked()
                            {
                                asked = Some("recurrence");
                            }
                        });
                        form_row(ui, "location", 43.0, |ui| {
                            let room = (ui.available_width() - switch_width(ui, tl!("Teams meeting")) - ui.spacing().item_spacing.x).max(70.0);
                            ui.allocate_ui_with_layout(vec2(room, 24.0), Layout::left_to_right(Align::Center), |ui| {
                                text_line(ui, pass, "location", &mut self.location, tl!("Add a location"))
                            });
                            if ui.add_enabled_ui(!self.guest, |ui| switch(ui, tl!("Teams meeting"), self.online)).inner {
                                asked = Some("teams");
                            }
                        });
                        if self.online || self.proposals > 0 || !self.categories.is_empty() || matches!(self.scope, Some(Scope::One(_))) {
                            asked = self.additional_fields(ui, pass, &app.session, true).or(asked);
                        }
                        ui.separator();
                        notes(ui, app, &mut self.description, height - 343.0);
                    });
                });
            });
            pass.t = t;
            if side > 0.0 {
                ui.allocate_ui_with_layout(vec2(side, height), Layout::top_down(Align::Min), |ui| {
                    self.day_preview(ui, app, pass, side, height, attending.is_none());
                });
            }
        });
        asked
    }
}

impl EventForm {
    fn day_preview(&mut self, ui: &mut Ui, app: &MailApp, pass: &mut Pass, width: f32, height: f32, editable: bool) {
        let t = pass.t;
        let key = ui.scope_id().with("event-day-preview");
        let draft = self.shown_day();
        let (last, mut day) = ui.ctx().data(|d| d.get_temp::<(Date, Date)>(key)).unwrap_or((draft, draft));
        if last != draft {
            day = draft;
        }
        let bg = if t.dark { Color32::from_gray(43) } else { t.surface };
        egui::Frame::NONE.fill(bg).corner_radius(14).show(ui, |ui| {
            ui.set_width(width);
            ui.set_height(height);
            ui.horizontal(|ui| {
                ui.set_min_height(42.0);
                ui.add_space(8.0);
                for (symbol, delta, label) in [("‹", -1, tl!("Previous day")), ("▦", 0, tl!("Today")), ("›", 1, tl!("Next day"))] {
                    if ui.add(egui::Button::new(symbol).frame(false)).on_hover_text(label).clicked() {
                        day = if delta == 0 { app.session.today() } else { day.add_days(delta) };
                    }
                }
                ui.add(egui::Label::new(RichText::new(crate::dates::weekday_month_day(day)).strong()).truncate());
            });
            ui.ctx().data_mut(|d| d.insert_temp(key, (draft, day)));
            let events = crate::my_day::day_events(ui, &app.session, day);
            let (head, _) = ui.allocate_exact_size(vec2(width, 60.0), Sense::hover());
            let gutter = 50.0_f32.min(width * 0.25);
            let x = head.left() + gutter;
            let col = Rect::from_min_max(pos2(x, head.top()), head.max);
            let zone = crate::zones::bar_label(app.session.zone(), &app.session.prefs.zone_label, app.session.now()).replacen("UTC", "GMT", 1);
            crate::theme::paint_clipped(
                ui.painter(),
                pos2(head.left() + 5.0, head.top() + 10.0),
                gutter - 8.0,
                &zone,
                crate::theme::medium(9.0),
                t.text_dim,
            );
            ui.painter().text(
                pos2(x + 8.0, head.top() + 5.0),
                Align2::LEFT_TOP,
                crate::dates::weekday_short(day.weekday()),
                crate::theme::medium(11.0),
                t.accent,
            );
            ui.painter().text(pos2(x + 8.0, head.top() + 18.0), Align2::LEFT_TOP, day.day.to_string(), crate::theme::semibold(16.0), t.accent);
            ui.painter().text(pos2(head.left() + 8.0, head.bottom() - 8.0), Align2::LEFT_BOTTOM, tl!("All day"), crate::theme::regular(10.0), t.text);
            if let Some(ev) = events.iter().filter_map(|o| app.session.mailbox.event(o.event)).find(|e| e.all_day) {
                crate::theme::paint_clipped(
                    ui.painter(),
                    pos2(x + 6.0, head.bottom() - 12.0),
                    col.width() - 10.0,
                    &ev.title,
                    crate::theme::medium(11.0),
                    t.text,
                );
            }
            ui.painter().vline(x, head.y_range(), Stroke::new(1.0, t.border));
            let hour = 52.0;
            let target = self.start().map_or(9, |s| s.hour).saturating_sub(2);
            egui::ScrollArea::vertical().id_salt(("editor-preview-hours", day)).auto_shrink([false, false]).show(ui, |ui| {
                let (grid, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0 * hour), Sense::click());
                let x = grid.left() + gutter;
                let visible = grid.intersect(ui.clip_rect());
                let y = |m: u32| grid.top() + m as f32 * hour / 60.0;
                let id = ui.scope_id().with("preview-start-hour");
                let seen = ui.ctx().data(|d| d.get_temp::<Date>(id));
                if seen != Some(day) {
                    ui.scroll_to_rect_animation(
                        Rect::from_min_size(pos2(x, y(u32::from(target) * 60)), vec2(1.0, 1.0)),
                        Some(Align::Min),
                        egui::style::ScrollAnimation::none(),
                    );
                    ui.ctx().data_mut(|d| d.insert_temp(id, day));
                }
                for h in 0..24 {
                    let top = y(h * 60);
                    if top + hour < visible.top() || top > visible.bottom() {
                        continue;
                    }
                    ui.painter().hline(x..=grid.right(), top, Stroke::new(1.0, t.border));
                    ui.painter().text(pos2(x - 6.0, top + 2.0), Align2::RIGHT_TOP, h.to_string(), crate::theme::regular(10.0), t.text_dim);
                }
                ui.painter().vline(x, visible.y_range(), Stroke::new(1.0, t.border));
                for o in events.iter() {
                    let Some(ev) = app.session.mailbox.event(o.event) else {
                        continue;
                    };
                    if ev.all_day || self.id == Some(ev.id) {
                        continue;
                    }
                    let start = if o.start.date < day { 0 } else { o.start.minutes_of_day() };
                    let end = if o.end.date > day { 1440 } else { o.end.minutes_of_day() };
                    let block = Rect::from_min_max(pos2(x + 2.0, y(start)), pos2(grid.right() - 5.0, y(end).max(y(start) + 12.0)));
                    if !block.intersects(visible) {
                        continue;
                    }
                    let c = app.session.mailbox.calendar(ev.calendar).map_or(t.accent, |c| c32(c.shown_color()));
                    ui.painter().rect_filled(block, 4.0, c.gamma_multiply(0.65));
                    crate::theme::paint_clipped(
                        &ui.painter().with_clip_rect(block.intersect(visible)),
                        block.left_top() + vec2(5.0, 8.0),
                        block.width() - 8.0,
                        &ev.title,
                        crate::theme::medium(11.0),
                        t.text,
                    );
                }
                if let (Some(start), Some(end)) = (self.start(), self.end())
                    && start.date == day
                    && !self.all_day
                {
                    let rect = Rect::from_min_max(
                        pos2(x + 2.0, y(start.minutes_of_day())),
                        pos2(grid.right() - 5.0, y(if end.date > day { 1440 } else { end.minutes_of_day() }).max(y(start.minutes_of_day()) + 6.0)),
                    );
                    ui.painter().rect(rect, 4.0, t.selection, Stroke::new(1.0, t.accent), egui::StrokeKind::Inside);
                }
                if editable
                    && resp.clicked()
                    && let Some(at) = resp.interact_pointer_pos()
                    && at.x >= x
                    && !self.all_day
                    && !self.guest
                {
                    let minute = (((at.y - grid.top()) / hour * 4.0).floor() as i64 * 15).clamp(0, 1425);
                    if let Some(start) = DateTime::new(day, (minute / 60) as u8, (minute % 60) as u8, 0) {
                        self.set_span_of_day(start, start.add_minutes(self.minutes.max(15)), pass.twelve);
                    }
                }
            });
        });
    }
}
