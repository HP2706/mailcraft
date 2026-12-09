// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Outlook for Mac settings. The sidebar, page selection and search share the same command paths
//! as direct links. Each detail page calls the account or preference handler used by File.

use super::*;
use egui::{Context, Id, RichText};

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
    ("General", &[item("settings/system", "System", "options")]),
];

// Links exposed by earlier versions and equivalent options known by their own names in search.
const MORE: &[Category] = &[
    item("settings/general", "General", "options"),
    item("settings/categories", "Categories", "categorize"),
    item("settings/fonts", "Fonts", "font"),
    item("settings/autocorrect", "AutoCorrect", "edit"),
    item("settings/spelling", "Spelling", "spelling"),
    item("settings/privacy", "Privacy", "lock"),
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

fn category_row(app: &mut MailApp, ui: &mut Ui, entry: &Category, current: &Category, browser: &mut Browser, t: &Tokens) {
    let label = tl!(entry.label);
    let supported = !matches!(entry.page, "settings/profiles" | "settings/copilot");
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), if supported { Sense::click() } else { Sense::hover() });
    let selected = entry.page == current.page;
    if selected || resp.hovered() && supported {
        ui.painter().rect_filled(r, 5.0, if selected { t.selection } else { t.hover_subtle });
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(r, 5.0, Stroke::new(1.0, t.focus_ring), egui::StrokeKind::Inside);
    }
    let ink = if supported { t.text } else { t.text_disabled };
    let rtl = crate::rtl::is_rtl();
    let icon = Rect::from_center_size(pos2(crate::rtl::x_at(r, 14.0), r.center().y), vec2(16.0, 16.0));
    icons::paint(ui.painter(), icon, entry.icon, if supported { t.icon } else { t.text_disabled }, ink);
    crate::theme::paint_clipped_from(
        ui.painter(),
        pos2(crate::rtl::x_at(r, 30.0), r.center().y),
        (r.width() - 36.0).max(0.0),
        label,
        regular(13.0),
        ink,
        rtl,
    );
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::TreeItem, supported, selected, label));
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
    let search = ui.add(
        egui::TextEdit::singleline(&mut browser.query)
            .id(Id::unique("settings-search-field"))
            .hint_text(tl!("Search"))
            .desired_width(f32::INFINITY)
            .char_limit(180),
    );
    search.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Search Settings")));
    app.hit.add("settingsSearch", 0, search.rect);
    ui.add_space(6.0);
    let query = browser.query.trim().to_lowercase();
    let mut matched = false;
    egui::ScrollArea::vertical().id_salt("settings-outline").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (group, entries) in GROUPS.iter().copied().chain((!query.is_empty()).then_some(("Options", MORE))) {
            let group_matches = tl!(group).to_lowercase().contains(&query);
            let mut rows = entries.iter().filter(|c| group_matches || tl!(c.label).to_lowercase().contains(&query)).peekable();
            if rows.peek().is_none() {
                continue;
            }
            matched = true;
            ui.add_space(6.0);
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

fn details(app: &mut MailApp, ui: &mut Ui, entry: &Category, t: &Tokens) {
    match entry.page {
        "settings/accounts" => {
            section(ui, tl!("Mail Accounts"), t);
            if app.session.mailbox.accounts.iter().any(|a| Some(a.id) != app.session.mailbox.placeholder()) {
                account_cards(app, ui, t);
            }
            if ui.button(tl!("Add Account")).clicked() {
                let _ = app.run("ui.dialog", json!({"name": "account"}));
            }
            ui.add_space(18.0);
            section(ui, tl!("Additional Microsoft Accounts"), t);
            ui.label(tl!(
                "If you have a subscription on a Microsoft account that is setup with a non-Microsoft email address (Gmail, Yahoo, etc.) add it here."
            ));
            ui.add_enabled(false, egui::Button::new(tl!("Add Subscription Account")));
        }
        "settings/appearance" => {
            appearance_options(app, ui, t);
            font_size_option(app, ui);
        }
        "settings/system" | "settings/general" => {
            general_options(app, ui, t);
            language_option(app, ui);
        }
        "settings/notifications" => crate::alerts::options(app, ui, t),
        "settings/fonts" => font_size_option(app, ui),
        "settings/autocorrect" => autocorrect_options(app, ui),
        "settings/spelling" => spelling_options(app, ui, t),
        "settings/reading" => {
            read_option(app, ui);
            light_message_option(app, ui);
        }
        "settings/message-list" => {
            preview_option(app, ui);
            swipe_options(app, ui);
            crate::favorites_sync::options(app, ui, t);
        }
        "settings/composing" => {
            reply_option(app, ui);
            reply_window_option(app, ui);
            undo_send_option(app, ui);
        }
        "settings/automatic-replies" => crate::auto_replies::info_tiles(app, ui, t),
        "settings/signatures" => crate::signatures::page(app, ui, t),
        "settings/calendar" => calendar_options(app, ui),
        "settings/work-schedule" => crate::calendar_view::work_hours_option(app, ui),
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

fn region(ui: &mut Ui, key: &str, rect: Rect) -> Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(key).max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

pub(crate) fn show(app: &mut MailApp, ctx: &Context) {
    let t = Tokens::get(ctx);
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
        let compact = size.x < 520.0;
        let had_dialog = app.dialog.is_some();
        if !had_dialog && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            browser.show_list = true;
            ui.memory_mut(|m| m.request_focus(Id::unique("settings-search-field")));
        }
        let mut close = false;
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        app.hit.add("settingsWindow", 0, r);
        let sidebar_width = if compact { if browser.show_list { r.width() } else { 0.0 } } else { 212.0 };
        let (mut side, mut main) = r.split_left_right_at_x(r.left() + sidebar_width);
        if crate::rtl::is_rtl() {
            (main, side) = r.split_left_right_at_x(r.right() - sidebar_width);
        }
        if side.width() > 0.0 {
            ui.painter().rect_filled(side, 0.0, t.panel);
            let x = if crate::rtl::is_rtl() { side.left() } else { side.right() };
            ui.painter().vline(x, side.y_range(), Stroke::new(1.0, t.border));
        }
        let top = Rect::from_min_max(r.min, pos2(r.right(), r.top() + 46.0));
        let mut bar = region(ui, "settings-titlebar", top.shrink2(vec2(12.0, 4.0)));
        bar.horizontal_centered(|ui| {
            if embedded {
                let close_button = crate::widgets::icon_button(ui, "close", tl!("Close Settings"), 15.0, true);
                app.hit.add("settingsClose", 0, close_button.rect);
                close = close_button.clicked();
            } else {
                ui.add_space(if compact { 72.0 } else { 28.0 });
            }
            if compact {
                let toggle = crate::widgets::icon_button(ui, "folderPane", tl!("Settings sidebar"), 17.0, true);
                app.hit.add("settingsSidebar", 0, toggle.rect);
                if toggle.clicked() {
                    browser.show_list = !browser.show_list;
                }
            } else {
                ui.add_space((sidebar_width - 60.0).max(0.0));
            }
            let back = crate::widgets::icon_button(ui, "previous", tl!("Back"), 17.0, browser.index > 0);
            app.hit.add("settingsBack", 0, back.rect);
            if back.clicked() {
                browser.travel(app, browser.index.saturating_sub(1));
            }
            let forward = crate::widgets::icon_button(ui, "next", tl!("Forward"), 17.0, browser.index + 1 < browser.history.len());
            app.hit.add("settingsForward", 0, forward.rect);
            if forward.clicked() {
                browser.travel(app, browser.index + 1);
            }
            ui.label(RichText::new(tl!(current.label)).font(semibold(17.0)).color(t.text));
        });
        if side.width() > 0.0 {
            let bounds = Rect::from_min_max(pos2(side.left() + 10.0, top.bottom()), side.max - vec2(10.0, 8.0));
            let mut nav = region(ui, "settings-sidebar", bounds);
            sidebar(app, &mut nav, current, &mut browser, &t);
        }
        if main.width() > 0.0 {
            let bounds = Rect::from_min_max(pos2(main.left() + 20.0, top.bottom() + 14.0), main.max - vec2(20.0, 16.0));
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
            .frame(egui::Frame::window(&ctx.global_style()).fill(t.surface).inner_margin(0).corner_radius(10.0))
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
        let builder = crate::windows::like_main(ctx, builder);
        crate::windows::show_own_window(ctx, egui::ViewportId::from_hash_of("mac-settings"), builder, |ui, _| {
            let child = ui.ctx().clone();
            let closed = child.input(|i| i.viewport().close_requested());
            let panel = egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t.surface)).show(ui, |ui| {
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
