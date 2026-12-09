// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Outlook for Mac settings. The sidebar, page selection and search share the same command paths
//! as direct links. Each detail page calls the account or preference handler used by File.

use super::*;
use egui::{Context, Id, RichText};

mod appearance;

#[derive(Clone, Copy)]
struct Category {
    page: &'static str,
    label: &'static str,
    icon: &'static str,
}

const fn item(page: &'static str, label: &'static str, icon: &'static str) -> Category {
    Category { page, label, icon }
}

const GROUPS: &[(&str, &[Category])] = &[
    (
        "Quick Settings",
        &[
            item("settings/accounts", "Accounts", "account"),
            item("settings/profiles", "Profiles", "people"),
            item("settings/appearance", "Appearance", "theme"),
            item("settings/notifications", "Notifications & Sounds", "reminder"),
            item("settings/copilot", "Copilot", "suggest"),
        ],
    ),
    (
        "Mail",
        &[
            item("settings/reading", "Reading", "readingPane"),
            item("settings/message-list", "Message List", "mail"),
            item("settings/automatic-replies", "Automatic Replies", "reply"),
            item("settings/composing", "Composing", "newMail"),
            item("settings/signatures", "Signatures", "signature"),
            item("settings/junk", "Junk", "junk"),
            item("settings/rules", "Rules", "rules"),
        ],
    ),
    (
        "Calendar",
        &[
            item("settings/calendar", "Viewing", "calendar"),
            item("settings/work-schedule", "Work Schedule", "schedule"),
            item("settings/my-day", "My Day", "today"),
        ],
    ),
    ("General", &[item("settings/system", "System", "options"), item("settings/privacy", "Privacy", "lock")]),
];

// Links exposed by earlier versions and equivalent options known by their own names in search.
const MORE: &[Category] = &[
    item("settings/general", "General", "options"),
    item("settings/categories", "Categories", "categorize"),
    item("settings/fonts", "Fonts", "font"),
    item("settings/autocorrect", "AutoCorrect", "edit"),
    item("settings/spelling", "Spelling", "spelling"),
];

fn category(page: &str) -> Option<&'static Category> {
    let path = if page == "settings" { "settings/accounts" } else { page };
    GROUPS.iter().flat_map(|(_, items)| items.iter()).chain(MORE).find(|item| item.page == path)
}

pub(crate) fn is_page(page: &str) -> bool {
    category(page).is_some()
}

fn navigate(app: &mut MailApp, page: &str) {
    let _ = app.run("ui.backstage", json!({"value": true, "page": page}));
}

#[derive(Clone, Default)]
struct Browser {
    query: String,
    history: Vec<String>,
    index: usize,
    last_frame: u64,
    show_list: bool,
    owns_dialog: bool,
}

impl Browser {
    fn record(&mut self, page: &str) {
        if self.history.get(self.index).is_some_and(|s| s == page) {
            return;
        }
        self.history.truncate(self.index + 1);
        self.history.push(page.to_owned());
        self.index = self.history.len() - 1;
    }

    fn travel(&mut self, app: &mut MailApp, index: usize) {
        if let Some(page) = self.history.get(index) {
            self.index = index;
            self.query.clear();
            self.show_list = false;
            navigate(app, page);
        }
    }
}

fn badge_color(page: &str) -> egui::Color32 {
    use egui::Color32 as C;
    match page {
        "settings/accounts" | "settings/profiles" => C::from_rgb(35, 136, 238),
        "settings/appearance" => C::from_rgb(1, 188, 198),
        "settings/notifications" => C::from_rgb(244, 136, 102),
        "settings/reading" | "settings/composing" | "settings/automatic-replies" | "settings/signatures" => C::from_rgb(118, 94, 247),
        "settings/calendar" | "settings/work-schedule" | "settings/my-day" => C::from_rgb(66, 135, 0),
        _ => C::from_rgb(130, 148, 151),
    }
}

fn gray(dark: bool, day: u8, night: u8) -> egui::Color32 {
    egui::Color32::from_gray(if dark { night } else { day })
}

fn category_row(app: &mut MailApp, ui: &mut Ui, entry: &Category, current: &Category, browser: &mut Browser, t: &Tokens) {
    let label = tl!(entry.label);
    let supported = entry.page != "settings/profiles";
    let (r, resp) =
        ui.allocate_exact_size(vec2((ui.available_width() - 6.0).max(10.0), 32.0), if supported { Sense::click() } else { Sense::hover() });
    let selected = entry.page == current.page;
    if selected || resp.hovered() && supported {
        ui.painter().rect_filled(
            r,
            5.0,
            if selected && !t.dark {
                egui::Color32::from_rgb(0, 100, 230)
            } else if selected {
                egui::Color32::from_gray(68)
            } else {
                t.hover_subtle
            },
        );
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(r, 5.0, Stroke::new(1.0, t.focus_ring), egui::StrokeKind::Inside);
    }
    let ink = if selected {
        egui::Color32::WHITE
    } else if supported {
        t.text
    } else {
        t.text_disabled
    };
    let rtl = crate::rtl::is_rtl();
    let icon = Rect::from_center_size(pos2(crate::rtl::x_at(r, 19.0), r.center().y), vec2(20.0, 20.0));
    ui.painter().rect_filled(icon, 4.0, badge_color(entry.page));
    icons::paint(ui.painter(), icon.shrink(2.0), entry.icon, egui::Color32::WHITE, egui::Color32::WHITE);
    crate::theme::paint_clipped_from(
        ui.painter(),
        pos2(crate::rtl::x_at(r, 40.0), r.center().y),
        (r.width() - 47.0).max(0.0),
        label,
        regular(13.0),
        ink,
        rtl,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TreeItem, supported, label));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_selected(selected));
    if ui.is_rect_visible(r) {
        app.hit.add("settingsCategory", crate::ribbon::hit_id(entry.page), r);
    }
    if supported && resp.clicked() {
        browser.query.clear();
        browser.show_list = false;
        navigate(app, entry.page);
    }
}

fn sidebar(app: &mut MailApp, ui: &mut Ui, current: &Category, browser: &mut Browser, t: &Tokens) {
    let search = egui::Frame::NONE
        .fill(gray(t.dark, 211, 34))
        .corner_radius(14)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let (r, _) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::hover());
                icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(15.0, 15.0)), "search", t.text_dim, t.text_dim);
                ui.add(
                    egui::TextEdit::singleline(&mut browser.query)
                        .id(Id::unique("settings-search-field"))
                        .hint_text(tl!("Search"))
                        .frame(egui::Frame::NONE)
                        .desired_width(ui.available_width())
                        .char_limit(180),
                )
            })
            .inner
        })
        .inner;
    search.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Search Settings")));
    app.hit.add("settingsSearch", 0, search.rect);
    ui.add_space(6.0);
    let query = browser.query.trim().to_lowercase();
    let mut matched = false;
    egui::ScrollArea::vertical().id_salt("settings-outline").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (group, entries) in GROUPS.iter().copied().chain((!query.is_empty()).then_some(("Options", MORE))) {
            let group_matches = tl!(group).to_lowercase().contains(&query);
            let mut rows = entries.iter().filter(|c| group_matches || tl!(c.label).to_lowercase().contains(&query)).peekable();
            if rows.peek().is_none() {
                continue;
            }
            ui.add_space(if matched { 14.0 } else { 6.0 });
            matched = true;
            let title = ui.label(RichText::new(tl!(group)).font(semibold(11.0)).color(t.text_dim));
            title.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, tl!(group)));
            for entry in rows {
                category_row(app, ui, entry, current, browser, t);
            }
        }
        if !matched {
            ui.label(tl!("No matching settings"));
        }
    });
}

fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .fill(if ui.visuals().dark_mode { egui::Color32::from_rgb(43, 51, 55) } else { egui::Color32::from_gray(248) })
        .corner_radius(6)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;
            add(ui);
        });
}

fn account_link(ui: &mut Ui, label: &str, enabled: bool) -> egui::Response {
    let resp = ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(format!("＋  {label}")).font(regular(13.0)).color(if enabled {
            egui::Color32::from_rgb(0, 110, 233)
        } else {
            egui::Color32::GRAY
        }))
        .frame(false),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    resp
}

// A settings row is one labeled switch, so mouse, keyboard and accessibility activation
// all run the same command against the actual saved value.
pub(crate) fn switch(ui: &mut Ui, label: &str, on: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::click());
    let rtl = crate::rtl::is_rtl();
    let track = Rect::from_center_size(pos2(crate::rtl::x_at(r, r.width() - 18.0), r.center().y), vec2(36.0, 16.0));
    ui.painter().rect_filled(track, 8, if on { egui::Color32::from_rgb(0, 116, 255) } else { gray(ui.visuals().dark_mode, 220, 69) });
    let thumb = pos2(if on != rtl { track.right() - 8.0 } else { track.left() + 8.0 }, track.center().y);
    ui.painter().circle_filled(thumb, 6.5, egui::Color32::WHITE);
    crate::theme::paint_clipped_from(
        ui.painter(),
        pos2(crate::rtl::x_at(r, 0.0), r.center().y),
        (r.width() - 46.0).max(0.0),
        label,
        regular(13.0),
        gray(ui.visuals().dark_mode, 24, 240),
        rtl,
    );
    if resp.has_focus() {
        ui.painter().rect_stroke(r, 5, Stroke::new(1.0, egui::Color32::from_rgb(0, 107, 235)), egui::StrokeKind::Inside);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), on, label));
    resp.clicked()
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(8.0);
    let response = ui.label(RichText::new(title).font(semibold(13.0)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, title));
    ui.add_space(4.0);
}

fn pane_layout(app: &mut MailApp, ui: &mut Ui, t: &Tokens) {
    use mailcraft_engine::Pane;
    ui.label(tl!("Layout"));
    ui.add_space(8.0);
    ui.columns(3, |cols| {
        for (ui, (pane, code, name)) in cols.iter_mut().zip([
            (Pane::Right, "right", tl!("On the right")),
            (Pane::Bottom, "bottom", tl!("On the bottom")),
            (Pane::Off, "off", tl!("Hide")),
        ]) {
            ui.vertical_centered(|ui| {
                let w = ui.available_width().min(120.0);
                let (r, resp) = ui.allocate_exact_size(vec2(w, w * 0.67 + 24.0), Sense::click());
                let preview = Rect::from_min_size(r.min, vec2(w, w * 0.67));
                let selected = app.session.view.reading_pane == pane;
                ui.painter().rect_filled(preview, 6, gray(t.dark, 224, 31));
                let inner = preview.shrink(5.0);
                let shade = gray(t.dark, 174, 110);
                let line = gray(t.dark, 235, 213);
                let (rows, message) = match pane {
                    Pane::Right => {
                        let (rows, detail) = inner.split_left_right_at_x(inner.left() + inner.width() * 0.4);
                        (rows, Some(detail))
                    }
                    Pane::Bottom => {
                        let (rows, detail) = inner.split_top_bottom_at_y(inner.center().y);
                        (rows, Some(detail))
                    }
                    Pane::Off => (inner, None),
                };
                if let Some(detail) = message {
                    ui.painter().rect_filled(detail.shrink(1.0), 4, shade);
                }
                let count = if pane == Pane::Off { 4 } else { 2 };
                for i in 0..count {
                    let h = rows.height() / count as f32;
                    let row = Rect::from_min_size(pos2(rows.left(), rows.top() + i as f32 * h), vec2(rows.width(), h)).shrink(1.0);
                    ui.painter().rect_filled(row, 4, shade);
                    ui.painter().rect_filled(Rect::from_center_size(row.center(), vec2(row.width() * 0.83, row.height() * 0.42)), 4, line);
                }
                if selected || resp.has_focus() {
                    ui.painter().rect_stroke(preview, 6, Stroke::new(2.0, t.focus_ring), egui::StrokeKind::Outside);
                }
                ui.painter().text(pos2(r.center().x, r.bottom() - 8.0), egui::Align2::CENTER_CENTER, name, regular(12.5), t.text);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, name));
                app.hit.add("settingsPane", crate::ribbon::hit_id(code), r);
                if resp.clicked() {
                    let _ = app.run("view.readingPane", json!({"value":code}));
                }
            });
        }
    });
}

fn reading(app: &mut MailApp, ui: &mut Ui, t: &Tokens) {
    section(ui, tl!("Message List"));
    card(ui, |ui| {
        let group = app.session.view.conversations;
        if switch(ui, tl!("Group message list by conversation"), group) {
            let _ = app.run("view.conversations", json!({"value":!group}));
        }
        let expand = app.session.prefs.expand_selected_conversation;
        if switch(ui, tl!("Automatically expand a conversation when selected"), expand) {
            set_options(app, json!({"expandSelectedConversation": !expand}));
        }
    });
    section(ui, tl!("Reading Pane"));
    card(ui, |ui| {
        row(ui, tl!("Sort messages by"), |ui| {
            ui.add_enabled(false, egui::Button::new(tl!("Newest on top")));
        });
        row(ui, tl!("Show these message types"), |ui| {
            // Conversation threads include the messages from Sent Items.
            ui.add_enabled(false, egui::Checkbox::new(&mut true, tl!("Sent")));
        });
        pane_layout(app, ui, t);
    });
    section(ui, tl!("Message handling"));
    card(ui, |ui| {
        let focused = app.ui.focused_inbox;
        if switch(ui, tl!("Sort Messages into Focused and Other"), focused) {
            let _ = app.run("ui.focusedInbox", json!({"value":!focused}));
        }
        row(ui, tl!("Mark mail as read:"), |ui| {
            let mark = app.session.prefs.mark_read_on_open;
            let name = |value: bool| if value { tl!("When selection changes") } else { tl!("Manually") };
            let combo = egui::ComboBox::from_id_salt("settings-mark-read").selected_text(name(mark)).show_ui(ui, |ui| {
                for value in [true, false] {
                    if ui.selectable_label(mark == value, name(value)).clicked() {
                        set_options(app, json!({"markReadOnOpen":value}));
                    }
                }
            });
            ui.ctx().accesskit_node_builder(combo.response.id, |node| {
                node.set_label(tl!("Mark mail as read:"));
                node.set_value(name(mark));
            });
            app.hit.add("settingsMarkRead", 0, combo.response.rect);
        });
    });
    section(ui, tl!("Files"));
    card(ui, |ui| {
        row(ui, tl!("Download external images"), |ui| {
            let current = if app.ui.download_pictures {
                2
            } else if app.ui.download_pictures_from_contacts {
                1
            } else {
                0
            };
            let policies = [tl!("Never"), tl!("From contacts"), tl!("Always")];
            let combo = egui::ComboBox::from_id_salt("reading-external-images").selected_text(policies[current]).show_ui(ui, |ui| {
                for (choice, label) in policies.iter().enumerate() {
                    if ui.selectable_label(choice == current, *label).clicked() {
                        let _ = app.run("ui.downloadPicturesAutomatically", json!({"value":choice==2}));
                        let _ = app.run("ui.downloadPicturesFromContacts", json!({"value":choice==1}));
                    }
                }
            });
            ui.ctx().accesskit_node_builder(combo.response.id, |node| {
                node.set_label(tl!("Download external images"));
                node.set_value(policies[current]);
            });
            app.hit.add("settingsExternalImages", 0, combo.response.rect);
        });
        ui.add_enabled_ui(false, |ui| {
            switch(ui, tl!("Open files in Microsoft 365 apps for Mac whenever possible"), false);
        });
    });
}

fn details(app: &mut MailApp, ui: &mut Ui, entry: &Category, t: &Tokens) {
    match entry.page {
        "settings/accounts" => {
            card(ui, |ui| {
                ui.label(RichText::new(tl!("Mail Accounts")).font(regular(13.0)));
                if app.session.mailbox.accounts.iter().any(|a| Some(a.id) != app.session.mailbox.placeholder()) {
                    account_cards(app, ui, t);
                }
                ui.add_space(4.0);
                if account_link(ui, tl!("Add Account"), true).clicked() {
                    let _ = app.run("ui.dialog", json!({"name": "account"}));
                }
            });
            ui.add_space(6.0);
            card(ui, |ui| {
                ui.label(RichText::new(tl!("Additional Microsoft Accounts")).font(regular(13.0)));
                ui.label(RichText::new(tl!("If you have a subscription on a Microsoft account that is setup with a non-Microsoft email address (Gmail, Yahoo, etc.) add it here.")).font(regular(11.5)).color(t.text_dim));
                account_link(ui, tl!("Add Subscription Account"), false);
            });
        }
        "settings/appearance" => appearance::show(app, ui, t),
        "settings/system" => {
            card(ui, |ui| {
                ui.label(tl!("Density preference"));
                ui.horizontal_wrapped(|ui| {
                    for (label, tight) in [(tl!("Roomy"), false), (tl!("Compact"), true)] {
                        if ui.radio(app.session.prefs.tight_spacing == tight, label).clicked() {
                            let _ = app.run("view.density", json!({"value": tight}));
                        }
                    }
                });
                font_size_option(app, ui);
            });
        }
        "settings/general" => {
            general_options(app, ui, t);
            language_option(app, ui);
        }
        "settings/notifications" => {
            ui.label(RichText::new(tl!("Messages")).font(semibold(13.0)));
            card(ui, |ui| {
                if switch(ui, tl!("Display new message alert on desktop"), app.ui.alert_new_mail) {
                    let _ = app.run("ui.desktopAlerts", json!({"newMail": !app.ui.alert_new_mail}));
                }
            });
            ui.add_space(12.0);
            ui.label(RichText::new(tl!("Events")).font(semibold(13.0)));
            card(ui, |ui| {
                if switch(ui, tl!("Show reminders"), app.ui.alert_reminders) {
                    let _ = app.run("ui.desktopAlerts", json!({"reminders": !app.ui.alert_reminders}));
                }
            });
        }
        "settings/copilot" => {
            card(ui, |ui| {
                ui.label(tl!("Account"));
            });
            card(ui, |ui| {
                ui.label(tl!("This feature is unavailable for this account."));
            });
        }
        "settings/fonts" => font_size_option(app, ui),
        "settings/autocorrect" => autocorrect_options(app, ui),
        "settings/spelling" => spelling_options(app, ui, t),
        "settings/reading" => reading(app, ui, t),
        "settings/message-list" => {
            ui.label(RichText::new(tl!("Customize")).font(semibold(13.0)));
            card(ui, |ui| {
                let images = app.ui.show_sender_image;
                if switch(ui, tl!("Show sender image"), images) {
                    let _ = app.run("ui.showSenderImage", json!({"value":!images}));
                }
                let preview = app.session.prefs.preview_lines > 0;
                if switch(ui, tl!("Show message preview"), preview) {
                    let _ = app.run("view.previewLines", json!({"value":if preview { 0 } else { 1 }}));
                }
                let groups = app.session.prefs.show_groups;
                if switch(ui, tl!("Show group headers"), groups) {
                    let _ = app.run("view.groups", json!({"value":!groups}));
                }
            });
            ui.add_space(12.0);
            ui.label(RichText::new(tl!("Swipe actions")).font(semibold(13.0)));
            card(ui, |ui| swipe_options(app, ui));
        }
        "settings/composing" => {
            ui.label(RichText::new(tl!("Composing")).font(semibold(13.0)));
            card(ui, |ui| {
                for (label, state, command) in [
                    (tl!("Show CC field by default"), app.ui.show_cc, "ui.showCc"),
                    (tl!("Show BCC field by default"), app.ui.show_bcc, "ui.showBcc"),
                    (tl!("Open new messages and replies in a separate window"), app.ui.replies_in_window, "ui.repliesInWindow"),
                ] {
                    if switch(ui, label, state) {
                        let _ = app.run(command, json!({"value":!state}));
                    }
                }
            });
            ui.add_space(12.0);
            ui.label(RichText::new(tl!("Undo Send")).font(semibold(13.0)));
            card(ui, |ui| undo_send_option(app, ui));
            ui.add_space(12.0);
            ui.label(RichText::new(tl!("Replies and forwards")).font(semibold(13.0)));
            card(ui, |ui| reply_option(app, ui));
        }
        "settings/automatic-replies" => {
            ui.label(tl!("Use automatic replies to let others know you are on vacation or aren't available to respond to email."));
            card(ui, |ui| {
                ui.label(tl!("Account"));
                crate::auto_replies::info_tiles(app, ui, t);
            });
        }
        "settings/signatures" => crate::signatures::page(app, ui, t),
        "settings/calendar" => {
            ui.label(RichText::new(tl!("Calendar options")).font(semibold(13.0)));
            card(ui, |ui| calendar_viewing_options(app, ui));
        }
        "settings/work-schedule" => {
            card(ui, |ui| work_schedule_options(app, ui));
            ui.add_space(12.0);
            ui.label(RichText::new(tl!("Time zones")).font(semibold(13.0)));
            card(ui, |ui| {
                let prefs = app.session.prefs.clone();
                time_zones(app, ui, &prefs);
            });
        }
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
        page => {
            let (label, dialog) = match page {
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

fn toolbar_button(ui: &mut Ui, icon: &str, name: &str, size: f32, enabled: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size + 10.0, size + 8.0), if enabled { Sense::click() } else { Sense::hover() });
    let ink = if enabled { gray(ui.visuals().dark_mode, 70, 235) } else { gray(ui.visuals().dark_mode, 179, 84) };
    if enabled && (resp.hovered() || resp.has_focus()) {
        ui.painter().rect_filled(rect, 5, gray(ui.visuals().dark_mode, 219, 64));
    }
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(size, size)), icon, ink, ink);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    resp
}

fn region(ui: &mut Ui, key: &str, rect: Rect) -> Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(key).max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

pub(crate) fn show(app: &mut MailApp, ctx: &Context) {
    let t = Tokens::get(ctx);
    let background = gray(t.dark, 255, 31);
    let room = ctx.content_rect();
    let size = vec2((room.width() - 16.0).clamp(150.0, 808.0), (room.height() - 16.0).clamp(120.0, 626.0));
    let id = Id::unique("mac_settings");
    let state = id.with("browser");
    let frame = ctx.cumulative_frame_nr();
    let mut browser = ctx.data(|d| d.get_temp::<Browser>(state)).filter(|b| frame <= b.last_frame + 1).unwrap_or_default();
    browser.last_frame = frame;
    let Some(current) = category(&app.ui.backstage_page) else { return };
    browser.record(current.page);
    let mut draw = |ui: &mut Ui, size: egui::Vec2, embedded: bool| {
        let visuals = if t.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        ui.visuals_mut().clone_from(&visuals);
        ui.visuals_mut().override_text_color = Some(gray(t.dark, 22, 240));
        let compact = size.x < 520.0;
        let had_dialog = app.dialog.is_some();
        if !had_dialog && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            browser.show_list = true;
            ui.memory_mut(|m| m.request_focus(Id::unique("settings-search-field")));
        }
        let mut close = false;
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        app.hit.add("settingsWindow", 0, r);
        let sidebar_width = if compact { if browser.show_list { r.width() } else { 0.0 } } else { 224.0 };
        let (mut side, mut main) = r.split_left_right_at_x(r.left() + sidebar_width);
        if crate::rtl::is_rtl() {
            (main, side) = r.split_left_right_at_x(r.right() - sidebar_width);
        }
        if side.width() > 0.0 {
            let inset = Rect::from_min_max(side.min + vec2(8.0, 8.0), side.max - vec2(0.0, 8.0));
            ui.painter().rect_filled(inset, 16.0, gray(t.dark, 241, 12));
            if t.dark {
                ui.painter().rect_filled(
                    Rect::from_min_max(inset.min, pos2(inset.right(), inset.top() + 90.0)),
                    egui::CornerRadius { nw: 16, ne: 16, sw: 0, se: 0 },
                    background,
                );
                ui.painter().rect_stroke(inset, 16.0, Stroke::new(1.0, gray(true, 0, 60)), egui::StrokeKind::Inside);
            }
        }
        let top = Rect::from_min_max(r.min, pos2(r.right(), r.top() + 46.0));
        let rtl = crate::rtl::is_rtl();
        let start = if compact { 78.0 } else { sidebar_width + 10.0 };
        if embedded {
            let at = pos2(crate::rtl::x_at(r, 26.0), top.top() + 26.0);
            let close_button = ui.interact(Rect::from_center_size(at, vec2(18.0, 18.0)), id.with("close"), Sense::click());
            ui.painter().circle_filled(at, 7.0, egui::Color32::from_rgb(255, 96, 93));
            if close_button.hovered() || close_button.has_focus() {
                icons::paint(ui.painter(), Rect::from_center_size(at, vec2(11.0, 11.0)), "close", t.text, t.text);
            }
            close_button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Close Settings")));
            app.hit.add("settingsClose", 0, close_button.rect);
            close = close_button.clicked();
        }
        let title_rect = Rect::from_min_max(
            pos2(if rtl { r.left() + 8.0 } else { r.left() + start }, top.top() + 8.0),
            pos2(if rtl { r.right() - start } else { r.right() - 8.0 }, top.bottom()),
        );
        let mut bar = region(ui, "settings-titlebar", title_rect);
        crate::rtl::line(&mut bar, |ui| {
            if compact {
                let toggle = toolbar_button(ui, "folderPane", tl!("Settings sidebar"), 17.0, true);
                app.hit.add("settingsSidebar", 0, toggle.rect);
                if toggle.clicked() {
                    browser.show_list = !browser.show_list;
                }
            }
            egui::Frame::NONE.fill(gray(t.dark, 242, 12)).corner_radius(17).inner_margin(egui::Margin::symmetric(4, 4)).show(ui, |ui| {
                crate::rtl::line(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let back = toolbar_button(ui, "previous", tl!("Back"), 17.0, browser.index > 0);
                    app.hit.add("settingsBack", 0, back.rect);
                    if back.clicked() {
                        browser.travel(app, browser.index.saturating_sub(1));
                    }
                    let forward = toolbar_button(ui, "next", tl!("Forward"), 17.0, browser.index + 1 < browser.history.len());
                    app.hit.add("settingsForward", 0, forward.rect);
                    if forward.clicked() {
                        browser.travel(app, browser.index + 1);
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tl!(current.label)).font(semibold(15.0)).color(gray(t.dark, 72, 240)));
        });
        if side.width() > 0.0 {
            let bounds = Rect::from_min_max(pos2(side.left() + 18.0, r.top() + 61.0), side.max - vec2(10.0, 10.0));
            let mut nav = region(ui, "settings-sidebar", bounds);
            sidebar(app, &mut nav, current, &mut browser, &t);
        }
        if main.width() > 0.0 {
            let bounds = Rect::from_min_max(pos2(main.left() + 20.0, r.top() + 72.0), main.max - vec2(20.0, 16.0));
            app.hit.add("settingsDetail", 0, bounds);
            let mut pane = region(ui, "settings-detail", bounds);
            egui::ScrollArea::vertical().id_salt(current.page).auto_shrink([false, false]).show(&mut pane, |ui| {
                ui.set_min_width(ui.available_width());
                crate::rtl::body(ui, |ui| details(app, ui, current, &t));
            });
        }
        if app.dialog.is_none() {
            close |= ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::W));
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                if browser.query.is_empty() {
                    close = true;
                } else {
                    browser.query.clear();
                }
            }
        }
        if !embedded && app.dialog.is_some() && (!had_dialog || browser.owns_dialog) {
            crate::dialogs::show(app, ui.ctx());
            app.windows.dialog_shown = true;
            browser.owns_dialog = app.dialog.is_some();
        } else {
            browser.owns_dialog = false;
        }
        close
    };
    let close = if ctx.embed_viewports() {
        egui::Window::new(tl!(current.label))
            .id(id)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .default_pos(room.center() - size / 2.0)
            .frame(egui::Frame::window(&ctx.global_style()).fill(background).inner_margin(0).corner_radius(10.0))
            .show(ctx, |ui| draw(ui, size, true))
            .and_then(|r| r.inner)
            .unwrap_or(false)
    } else {
        let builder = egui::ViewportBuilder::default()
            .with_title(tl!(current.label))
            .with_inner_size(size)
            .with_min_inner_size([340.0, 260.0])
            .with_resizable(true);
        #[cfg(target_os = "macos")]
        let builder = builder.with_fullsize_content_view(true).with_title_shown(false).with_titlebar_shown(true);
        let builder =
            if let Some(parent) = ctx.input(|i| i.viewport().outer_rect) { builder.with_position(parent.center() - size / 2.0) } else { builder };
        let builder = crate::windows::like_main(ctx, builder);
        crate::windows::show_own_window(ctx, egui::ViewportId::from_hash_of("mac-settings"), builder, |ui, _| {
            let child = ui.ctx().clone();
            let closed = child.input(|i| i.viewport().close_requested());
            let panel = egui::CentralPanel::default().frame(egui::Frame::NONE.fill(background)).show(ui, |ui| {
                let available = ui.available_size();
                draw(ui, available, false)
            });
            closed || panel.inner
        })
    };
    if close {
        let _ = app.run("ui.backstage", json!({"value": false}));
    }
    ctx.data_mut(|d| d.insert_temp(state, browser));
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
