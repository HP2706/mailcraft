// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mac-style settings browser. Each category leads to the same controls used by File › Options,
//! the account manager or the corresponding mail dialog.

use super::*;
use egui::{Context, Id, RichText};

struct Category {
    page: &'static str,
    label: &'static str,
    icon: &'static str,
}

const PERSONAL: &[Category] = &[
    Category { page: "settings/general", label: "General", icon: "options" },
    Category { page: "settings/accounts", label: "Accounts", icon: "account" },
    Category { page: "settings/notifications", label: "Notifications", icon: "reminder" },
    Category { page: "settings/categories", label: "Categories", icon: "categorize" },
    Category { page: "settings/fonts", label: "Fonts", icon: "font" },
    Category { page: "settings/autocorrect", label: "AutoCorrect", icon: "edit" },
    Category { page: "settings/spelling", label: "Spelling", icon: "spelling" },
];
const EMAIL: &[Category] = &[
    Category { page: "settings/reading", label: "Reading", icon: "mail" },
    Category { page: "settings/composing", label: "Composing", icon: "newMail" },
    Category { page: "settings/signatures", label: "Signatures", icon: "signature" },
    Category { page: "settings/rules", label: "Rules", icon: "rules" },
    Category { page: "settings/junk", label: "Junk", icon: "junk" },
];
const OTHER: &[Category] = &[
    Category { page: "settings/calendar", label: "Calendar", icon: "calendar" },
    Category { page: "settings/my-day", label: "My Day", icon: "today" },
    Category { page: "settings/privacy", label: "Privacy", icon: "lock" },
];
const GROUPS: &[(&str, &[Category])] = &[("Personal Settings", PERSONAL), ("Email", EMAIL), ("Other", OTHER)];

fn category(page: &str) -> Option<&'static Category> {
    GROUPS.iter().flat_map(|(_, items)| items.iter()).find(|item| item.page == page)
}

pub(crate) fn is_page(page: &str) -> bool {
    page == "settings" || category(page).is_some()
}

fn navigate(app: &mut MailApp, page: &str) {
    let _ = app.run("ui.backstage", json!({"value": true, "page": page}));
}

/// Category buttons are individually focusable. The row count follows the available width,
/// including for narrowed windows and larger interface text.
fn groups(app: &mut MailApp, ui: &mut Ui, query: &str, t: &Tokens) {
    let query = query.trim().to_lowercase();
    let mut matched = false;
    for (group, all) in GROUPS {
        let items: Vec<_> = all
            .iter()
            .filter(|item| {
                (item.page != "settings/notifications" || app.services.alert.is_some())
                    && (tl!(item.label).to_lowercase().contains(&query) || tl!(*group).to_lowercase().contains(&query))
            })
            .collect();
        if items.is_empty() {
            continue;
        }
        matched = true;
        let fill = if *group == "Email" { t.surface_sunken } else { t.surface };
        egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(tl!(*group)).font(semibold(13.0)).color(t.text));
            let columns = ((ui.available_width() / 84.0).floor() as usize).clamp(1, 8);
            let width = (ui.available_width() / columns as f32 - 2.0).clamp(52.0, 100.0);
            for row in items.chunks(columns) {
                crate::rtl::line(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for item in row {
                        let label = tl!(item.label);
                        let (r, resp) = ui.allocate_exact_size(vec2(width, 65.0), Sense::click());
                        if resp.hovered() || resp.has_focus() {
                            ui.painter().rect_filled(r, 8.0, t.hover);
                        }
                        if resp.has_focus() {
                            ui.painter().rect_stroke(r, 8.0, Stroke::new(1.0, t.focus_ring), egui::StrokeKind::Inside);
                        }
                        let icon = Rect::from_center_size(pos2(r.center().x, r.min.y + 21.0), vec2(27.0, 27.0));
                        icons::paint(ui.painter(), icon, item.icon, t.icon, t.accent);
                        let mut job = egui::text::LayoutJob::simple(label.to_owned(), regular(12.0), t.text, width - 4.0);
                        job.wrap.max_rows = 2;
                        job.halign = egui::Align::Center;
                        ui.painter().galley(pos2(r.center().x, r.min.y + 40.0), ui.painter().layout_job(job), t.text);
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                        app.hit.add("settingsCategory", crate::ribbon::hit_id(item.page), r);
                        if resp.clicked() {
                            navigate(app, item.page);
                        }
                    }
                });
            }
        });
    }
    if !matched {
        ui.vertical_centered(|ui| ui.label(tl!("No matching settings")));
    }
}

fn details(app: &mut MailApp, ui: &mut Ui, item: &Category, t: &Tokens) {
    if item.page != "settings/signatures" {
        heading(ui, tl!(item.label), t);
    }
    match item.page {
        "settings/general" => {
            general_options(app, ui, t);
            language_option(app, ui);
        }
        "settings/accounts" => {
            accounts_list(app, ui, t);
            account_options(app, ui, t);
            download_option(app, ui);
        }
        "settings/notifications" => crate::alerts::options(app, ui, t),
        "settings/fonts" => font_size_option(app, ui),
        "settings/autocorrect" => autocorrect_options(app, ui),
        "settings/spelling" => spelling_options(app, ui, t),
        "settings/reading" => {
            read_option(app, ui);
            preview_option(app, ui);
            light_message_option(app, ui);
            swipe_options(app, ui);
            crate::favorites_sync::options(app, ui, t);
        }
        "settings/composing" => {
            reply_option(app, ui);
            reply_window_option(app, ui);
            undo_send_option(app, ui);
        }
        "settings/signatures" => crate::signatures::page(app, ui, t),
        "settings/calendar" => calendar_options(app, ui),
        "settings/my-day" => {
            let mut shown = app.ui.my_day_open;
            if ui.checkbox(&mut shown, tl!("Show My Day")).changed() {
                let _ = app.run("ui.myDay", json!({"value": shown}));
            }
        }
        "settings/privacy" => {
            picture_options(app, ui, t);
            crate::security::options(app, ui, t);
        }
        _ => {
            let (label, dialog) = match item.page {
                "settings/categories" => (tl!("Manage Categories"), "categories"),
                "settings/rules" => (tl!("Manage Rules"), "rules"),
                "settings/junk" => (tl!("Junk Email Options"), "junkOptions"),
                _ => return,
            };
            if ui.button(label).clicked() {
                let _ = app.run("ui.dialog", json!({"name": dialog}));
            }
        }
    }
}

pub(crate) fn show(app: &mut MailApp, ctx: &Context) {
    let t = Tokens::get(ctx);
    let room = ctx.content_rect();
    let width = (room.width() - 24.0).clamp(220.0, 760.0);
    let max_height = (room.height() - 40.0).max(120.0);
    let id = Id::unique("mac_settings");
    let search_id = id.with("query");
    let mut query = ctx.data(|d| d.get_temp::<String>(search_id)).unwrap_or_default();
    let current = category(&app.ui.backstage_page);
    let mut close = false;
    egui::Window::new(tl!("Settings"))
        .id(id)
        .title_bar(false)
        .collapsible(false)
        .default_pos(pos2(room.center().x - width / 2.0, room.center().y - max_height.min(440.0) / 2.0))
        .resizable(false)
        .frame(egui::Frame::window(&ctx.global_style()).fill(t.surface).inner_margin(0).corner_radius(12.0))
        .show(ctx, |ui| {
            ui.set_width(width);
            let header = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let close_button = crate::widgets::icon_button(ui, "close", tl!("Close"), 15.0, true);
                    close_button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Close Settings")));
                    app.hit.add("settingsClose", 0, close_button.rect);
                    close = close_button.clicked();
                    ui.label(RichText::new(tl!("Settings")).font(semibold(15.0)));
                    if width > 450.0 {
                        ui.add_space((ui.available_width() - 235.0).max(0.0));
                    }
                    let show_all = ui.button(tl!("Show All"));
                    app.hit.add("settingsShowAll", 0, show_all.rect);
                    if show_all.clicked() {
                        query.clear();
                        navigate(app, "settings");
                    }
                    let search = ui.add(egui::TextEdit::singleline(&mut query).hint_text(tl!("Search")).desired_width(135.0));
                    app.hit.add("settingsSearch", 0, search.rect);
                    if search.changed() {
                        navigate(app, "settings");
                    }
                });
            });
            ui.painter().line_segment([header.response.rect.left_bottom(), header.response.rect.right_bottom()], Stroke::new(1.0, t.border));
            egui::ScrollArea::vertical()
                .id_salt(("settings-scroll", app.ui.backstage_page.as_str()))
                .max_height((max_height - 56.0).clamp(60.0, 510.0))
                .show(ui, |ui| {
                    if let Some(item) = current {
                        egui::Frame::NONE.inner_margin(16).show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            crate::rtl::body(ui, |ui| details(app, ui, item, &t));
                        });
                    } else {
                        groups(app, ui, &query, &t);
                    }
                });
        });
    if close {
        query.clear();
        let _ = app.run("ui.backstage", json!({"value": false}));
    }
    ctx.data_mut(|d| d.insert_temp(search_id, query));
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
