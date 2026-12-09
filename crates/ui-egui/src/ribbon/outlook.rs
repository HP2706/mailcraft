// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The single-row Outlook toolbar. Commands and their menus share the ribbon's dispatch,
//! enabled checks, keyboard shortcuts, popup handling and automation targets.

use super::*;

mod customize;

const HEIGHT: f32 = 52.0;
const CONTROL: f32 = 40.0;

pub(super) fn show(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let compose = app.session.view.module == Module::Mail && app.ui.tab == "Message" && crate::windows::compose_window::pane_compose(app).is_some();
    let background = if compose { crate::forms::event_surround(&t) } else { t.canvas };
    egui::Panel::top("ribbon").exact_size(HEIGHT).show_separator_line(false).frame(egui::Frame::NONE.fill(background)).show(ui, |ui| {
        let area = ui.max_rect().shrink2(vec2(8.0, 0.0));
        app.hit.add("ribbonBand", 0, area);
        let y = area.center().y;
        let home = app.session.view.module == Module::Mail && app.ui.tab == "Home";
        let people = app.session.view.module == Module::People && app.ui.tab == "Home";
        let mail = (home || compose) && !app.ui.ribbon_collapsed;
        let calendar_home = app.session.view.module == Module::Calendar && app.ui.tab == "Home";
        let pane_switch = (home || compose || people || calendar_home) && area.width() >= 360.0;
        let right = if pane_switch {
            let item = Item::big("readingPane", "My Day", "ui.myDay", no()).checked(app.ui.my_day_open);
            let rect = button_rect(area.right() - CONTROL, y, CONTROL);
            app.hit.add("myDayToggle", 0, rect);
            draw(app, ui, &t, &item, false, rect);
            rect.left() - 6.0
        } else {
            area.right()
        };
        let mut x = area.left();
        let mut overflow = Vec::new();
        if mail || (people && !app.ui.ribbon_collapsed) {
            let folders = Item::big("menuLines", "Folder Pane", "view.folderPane", no());
            draw(app, ui, &t, &folders, false, button_rect(x, y, CONTROL));
            x += CONTROL + 10.0;

            let action = if people { ("contact", "New Contact", "people.new") } else { ("newMail", "New Mail", "mail.new") };
            x = primary_action(app, ui, &t, x, y, area.width() >= 330.0, action);
            if app.session.view.folder_pane && area.width() > 900.0 {
                x = x.max(area.left() + app.ui.folder_pane_width - 8.0);
            }

            if compose || people {
                let tab = describe(app);
                let keys: &[&str] = if compose {
                    &["compose.send", "compose.discard", "ui.attach"]
                } else {
                    &["people.favorite", "categorize", "people.edit", "people.delete", "people.email", "people.meeting"]
                };
                for key in keys {
                    let Some(mut item) = tab.groups.iter().flat_map(|group| &group.items).find(|item| item.key == *key).cloned() else { continue };
                    if item.key == "people.favorite" {
                        item.label = if item.checked { "Remove from Favorites" } else { "Add to Favorites" };
                    } else if item.key == "people.edit" {
                        item.label = "Edit";
                    }
                    x = toolbar_action(app, ui, &t, item, area.width() >= 760.0, x, y, right, 0.0, &mut overflow);
                }
                if compose {
                    for key in ["signature", "compose.saveDraft"] {
                        if let Some(item) = tab.groups.iter().flat_map(|group| &group.items).find(|item| item.key == key) {
                            overflow.push(item.clone());
                        }
                    }
                }
            } else {
                let commands = customize::catalog(app, app.ui.outlook_toolbar.is_some());
                for (item, preferred) in customize::order(&commands, app.ui.outlook_toolbar.as_deref()) {
                    x = toolbar_action(app, ui, &t, item.clone(), area.width() >= 820.0, x, y, right, *preferred, &mut overflow);
                }
            }
        } else if calendar_home && !app.ui.ribbon_collapsed {
            x = calendar_toolbar(app, ui, &t, area, right, &mut overflow);
        } else if !app.ui.ribbon_collapsed {
            // The very same descriptors as the other layouts, including compose, calendar,
            // contacts, tasks and attachment actions. Locale and available width drive overflow.
            let mut tab = describe(app);
            if app.ui.tab == "Home" {
                let action = match app.session.view.module {
                    Module::Calendar => ("newAppointment", "New Event", "calendar.new"),
                    Module::People => ("newContact", "New Contact", "people.new"),
                    Module::Tasks => ("newTask", "New Task", "tasks.new"),
                    Module::Mail => ("newMail", "New Mail", "mail.new"),
                };
                x = primary_action(app, ui, &t, x, y, area.width() >= 330.0, action);
                for group in &mut tab.groups {
                    group.items.retain(|item| item.key != action.2);
                }
            }
            let rect = Rect::from_min_max(pos2(x, y - 18.0), pos2((right - CONTROL - 4.0).max(x), y + 18.0));
            simplified(app, ui, &t, &tab, rect);
            x = right - CONTROL;
        }
        let rect = button_rect(x.min(right - CONTROL), y, CONTROL);
        let res = ui.interact(rect, ui.scope_id().with("outlook_more"), Sense::click());
        let label = if home { tl!("More commands") } else { tl!("Toolbar options") };
        res.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        if !calendar_home || !overflow.is_empty() || res.hovered() || res.has_focus() {
            bg(ui, rect, &res, false, &t);
            let glyph = if home || compose || people || calendar_home { "more" } else { "ribbon" };
            icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(20.0, 20.0)), glyph, t.icon, t.icon);
        }
        if home {
            app.hit.add("ribbonMore", 0, rect);
        }
        app.hit.add("outlookToolbarMenu", 0, rect);
        ribbon_popup(app, egui::Popup::menu(&res.on_hover_text(label)), |ui, app| {
            for item in &overflow {
                more_entries(ui, app, &Button { item, drops: Vec::new() });
            }
            if !overflow.is_empty() {
                ui.separator();
            }
            mi_check(ui, app, "My Day", app.ui.my_day_open, "ui.myDay", no());
            mi(ui, app, "Settings", "ui.backstage", json!({"value":true, "page":"settings"}));
            mi(ui, app, "Undo", "edit.undo", no());
            mi(ui, app, "Redo", "edit.redo", no());
            mi(ui, app, "Search commands", "ui.dialog", json!({"name": "commands"}));
            ui.separator();
            for tab in tabs(app) {
                if tab == "File" {
                    mi(ui, app, "File", "ui.tab", json!({"tab": "File"}));
                } else {
                    ui.menu_button(tl!(tab), |ui| {
                        let contents = describe_tab(app, tab);
                        for group in &contents.groups {
                            ui.menu_button(tl!(group.title), |ui| group_entries(ui, app, group));
                        }
                    });
                }
            }
            ui.separator();
            submenu(ui, app, tl!("Ribbon Layout").to_string(), Menu::RibbonLayout);
            mi_check(ui, app, "Collapse the Ribbon", app.ui.ribbon_collapsed, "ui.collapseRibbon", no());
            if home {
                ui.separator();
                let customize = ui.button(tl!("Customize Toolbar…"));
                app.hit.add("customizeToolbar", 0, customize.rect);
                if customize.clicked() {
                    let choices = customize::catalog(app, true);
                    app.toolbar_editor =
                        Some(customize::order(&choices, app.ui.outlook_toolbar.as_deref()).iter().map(|(item, _)| item.key).collect());
                    ui.close();
                }
            }
        });
        if home {
            customize::editor(app, ui, area);
        } else {
            app.toolbar_editor = None;
        }
    });
}

/// Keep the command's dispatcher and dropdown when its button moves into the overflow menu.
fn toolbar_action(
    app: &mut MailApp,
    ui: &mut Ui,
    t: &Tokens,
    item: Item,
    labelled: bool,
    x: f32,
    y: f32,
    right: f32,
    preferred: f32,
    overflow: &mut Vec<Item>,
) -> f32 {
    let b = Button { item: &item, drops: Vec::new() };
    let natural = button_width(&b, labelled, label_width(ui, t, &item), Sizes::of(t));
    let width = if labelled { natural.max(preferred) } else { natural };
    let send = item.key == "compose.send";
    let arrow_width = if send { 26.0 } else { 0.0 };
    if x + width + arrow_width + CONTROL <= right && overflow.is_empty() {
        let button = button_rect(x, y, width);
        if send {
            let capsule = button_rect(x, y, width + arrow_width).shrink2(vec2(0.0, 4.0));
            ui.painter().rect_filled(capsule, 16, t.nav);
        }
        draw(app, ui, t, &item, labelled, button);
        if send {
            app.hit.add("composeSend", 0, button);
            let arrow = button_rect(button.right(), y, arrow_width);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(arrow).layout(egui::Layout::left_to_right(egui::Align::Center)));
            crate::send_later::arrow(&mut child, app);
        }
        x + width + arrow_width
    } else {
        overflow.push(item);
        x
    }
}

/// Calendar navigation and the view picker share the top row with New Event.
fn calendar_toolbar(app: &mut MailApp, ui: &mut Ui, t: &Tokens, area: Rect, right: f32, overflow: &mut Vec<Item>) -> f32 {
    let y = area.center().y;
    let wide = area.width() >= 700.0;
    let mut x = area.left();
    let folders = Item::big("menuLines", "Folder Pane", "view.folderPane", no());
    draw(app, ui, t, &folders, false, button_rect(x, y, CONTROL));
    x += CONTROL;
    x = primary_action(app, ui, t, x, y, wide, ("macCalendar", "New Event", "calendar.new"));
    if area.width() >= 880.0 && app.session.view.folder_pane {
        x = x.max(area.left() + app.ui.folder_pane_width - 8.0);
    }
    let mode = app.session.view.calendar;
    let days = mailcraft_engine::cmd::calendar_extra::days_shown(&app.session);
    let view_name = if mode == CalView::Day && days == 3 { "Three Day" } else { mode.label() };
    let picker = Item::big_menu("calendarViewMenu", "readingPane", view_name, "View", Menu::CalendarView);
    let filter = Item::big_menu("calendarFilterMenu", "macFilter", "Filter", "Filter", Menu::CalendarFilter)
        .checked(!app.session.view.calendar_list && app.ui.calendar_filter != crate::calendar_view::CalendarFilter::All);
    let mut end = right;
    let label_pickers = area.width() >= 1140.0;
    for (item, hit, reserved) in [(picker, "calendarViewMenu", 0.0), (filter, "calendarFilterMenu", 120.0)] {
        let w = if label_pickers { label_width(ui, t, &item) + 60.0 } else { 48.0 };
        if end - w - CONTROL >= x + reserved {
            let rect = button_rect(end - w, y, w);
            draw(app, ui, t, &item, label_pickers, rect);
            app.hit.add(hit, 0, rect);
            end = rect.left();
        } else {
            overflow.push(item);
        }
    }
    let more_x = end - CONTROL;
    end = more_x;
    for (icon, label, cmd) in [("macToday", "Today", "view.today"), ("previous", "Back", "view.previous"), ("next", "Forward", "view.next")] {
        let item = Item::big(icon, label, cmd, no());
        let named = wide && cmd == "view.today";
        let width = if named { label_width(ui, t, &item) + 42.0 } else { 28.0 };
        if x + width <= end {
            draw(app, ui, t, &item, named, button_rect(x, y, width));
            x += width;
        } else {
            overflow.push(item);
        }
    }
    let (from, to) = mailcraft_engine::cmd::view::calendar_range(&app.session);
    let title = if from == to && mode == CalView::Day {
        crate::dates::long(from)
    } else if mode == CalView::Month || from.year != to.year {
        let month = (mode == CalView::Month && app.session.view.selected_weeks().is_none()).then_some(app.session.view.date);
        crate::calendar_view::range_title(month, from, to)
    } else {
        format!("{} - {}", crate::dates::month_day_long(from), crate::dates::long_without_weekday(to))
    };
    // A real mailbox has no weather provider. Only the ephemeral sample has this forecast.
    if app.services.outlook_calendar_sample && end - x > 385.0 {
        let city = "New York, NY  8°C";
        let font = semibold(13.0);
        let width = crate::theme::text_width(ui.painter(), city, &font, 0.0, t.text) + 32.0;
        let left = x + (end - x - width) * 0.63;
        let rect = button_rect(left, y, width);
        ui.painter().circle_filled(pos2(left + 10.0, y), 10.0, t.orange);
        ui.painter().text(pos2(left + 29.0, y), Align2::LEFT_CENTER, city, font, t.text);
        ui.interact(rect, ui.scope_id().with("calendar_sample_weather"), Sense::hover()).on_hover_text(tl!("Sample weather"));
        app.hit.add("calendarSampleWeather", 0, rect);
        end = left;
    }
    if end > x + 20.0 {
        paint_clipped(ui.painter(), pos2(x + 8.0, y), end - x - 12.0, &title, semibold(14.0), t.text);
    }
    more_x
}

fn primary_action(
    app: &mut MailApp,
    ui: &mut Ui,
    t: &Tokens,
    x: f32,
    y: f32,
    named: bool,
    action: (&'static str, &'static str, &'static str),
) -> f32 {
    let (icon, label, command) = action;
    let new = Item::big(icon, label, command, no());
    let w = if named { (label_width(ui, t, &new) + 60.0).max(128.0) } else { CONTROL };
    let rect = button_rect(x, y, w);
    ui.painter().rect(rect, 20.0, t.nav, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
    // Give the primary action more breathing room inside its capsule.
    let resp = ui.interact(rect, ui.scope_id().with(command), Sense::click());
    let on = app.enabled(command);
    let ink = if on { t.text } else { t.text_disabled };
    if on && (resp.hovered() || resp.has_focus()) {
        ui.painter().rect_filled(rect.shrink(1.0), 19.0, t.hover);
    }
    let name = new.name();
    let left = if named { rect.center().x - (label_width(ui, t, &new) + 28.0) / 2.0 } else { rect.center().x - 10.0 };
    icons::paint(ui.painter(), Rect::from_center_size(pos2(left + 10.0, y), vec2(20.0, 20.0)), new.icon, ink, ink);
    if named {
        ui.painter().text(pos2(left + 28.0, y), Align2::LEFT_CENTER, &name, medium(14.0), ink);
    }
    app.hit.add("ribbon", hit_id(command), rect);
    resp.widget_info(|| new.widget_info(on));
    if command_tooltip(app, resp, &name, new.key, command).clicked() && on {
        run_ribbon_command(app, ui, command, &no());
    }
    rect.right() + 8.0
}

fn button_rect(left: f32, centre_y: f32, width: f32) -> Rect {
    Rect::from_min_size(pos2(left, centre_y - CONTROL / 2.0), vec2(width, CONTROL))
}

fn label_width(ui: &Ui, t: &Tokens, item: &Item) -> f32 {
    crate::theme::text_width(ui.painter(), &item.name(), &medium(14.0), 0.0, t.text)
}

fn draw(app: &mut MailApp, ui: &mut Ui, t: &Tokens, item: &Item, labelled: bool, rect: Rect) {
    let b = Button { item, drops: Vec::new() };
    simple_button(app, ui, t, &b, labelled, rect);
}
