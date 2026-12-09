// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The single-row Outlook toolbar. Commands and their menus share the ribbon's dispatch,
//! enabled checks, keyboard shortcuts, popup handling and automation targets.

use super::*;

const HEIGHT: f32 = 52.0;
const CONTROL: f32 = 40.0;

pub(super) fn show(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    egui::Panel::top("ribbon").exact_size(HEIGHT).show_separator_line(false).frame(egui::Frame::NONE.fill(t.canvas)).show(ui, |ui| {
        let area = ui.max_rect().shrink2(vec2(8.0, 0.0));
        app.hit.add("ribbonBand", 0, area);
        let y = area.center().y;
        let home = app.session.view.module == Module::Mail && app.ui.tab == "Home";
        let mail = home && !app.ui.ribbon_collapsed;
        let pane_switch = home && area.width() >= 360.0;
        let right = if pane_switch {
            let item = Item::big("readingPane", "Reading Pane", "view.readingPane", json!({
                "value": if app.session.view.reading_pane == Pane::Off { "right" } else { "off" }
            }));
            let rect = button_rect(area.right() - CONTROL, y, CONTROL);
            draw(app, ui, &t, &item, false, rect);
            rect.left() - 6.0
        } else {
            area.right()
        };
        let mut x = area.left();
        let mut overflow = Vec::new();
        if mail {
            let folders = Item::big("menuLines", "Folder Pane", "view.folderPane", no());
            draw(app, ui, &t, &folders, false, button_rect(x, y, CONTROL));
            x += CONTROL + 10.0;

            let new = Item::big("newMail", "New Mail", "mail.new", no());
            let named = area.width() >= 330.0;
            let w = if named { (label_width(ui, &t, &new) + 60.0).max(128.0) } else { CONTROL };
            let rect = button_rect(x, y, w);
            ui.painter().rect(rect, 20.0, t.nav, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
            // Give the primary action more breathing room inside its capsule.
            let resp = ui.interact(rect, ui.scope_id().with("new_mail"), Sense::click());
            let on = app.enabled("mail.new");
            let ink = if on { t.text } else { t.text_disabled };
            if on && (resp.hovered() || resp.has_focus()) {
                ui.painter().rect_filled(rect.shrink(1.0), 19.0, t.hover);
            }
            let name = new.name();
            let left = if named { rect.center().x - (label_width(ui, &t, &new) + 28.0) / 2.0 } else { rect.center().x - 10.0 };
            icons::paint(ui.painter(), Rect::from_center_size(pos2(left + 10.0, y), vec2(20.0, 20.0)), new.icon, ink, ink);
            if named {
                ui.painter().text(pos2(left + 28.0, y), Align2::LEFT_CENTER, &name, medium(14.0), ink);
            }
            app.hit.add("ribbon", hit_id("mail.new"), rect);
            resp.widget_info(|| new.widget_info(on));
            if command_tooltip(app, resp, &name, new.key, "mail.new").clicked() && on {
                run_ribbon_command(app, ui, "mail.new", &no());
            }
            x = rect.right() + 8.0;
            if app.session.view.folder_pane && area.width() > 900.0 {
                x = x.max(area.left() + app.ui.folder_pane_width - 8.0);
            }

            let read = app.session.focused_message().is_none_or(|m| m.read);
            let mut flag = Item::big("flag", "Flag", "mail.toggleFlag", no());
            flag.menu = Some(Menu::FollowUp);
            let commands = [
                (Item::big("delete", "Delete", "mail.delete", no()), 104.0),
                (Item::big("archive", "Archive", "mail.archive", no()), 110.0),
                (Item::big_menu("moveMessages", "move", "Move", "Move to Folder", Menu::MoveMessages), 99.0),
                (flag, 112.0),
                (Item::big(if read { "markUnread" } else { "markRead" }, if read { "Mark Unread" } else { "Mark Read" }, "mail.toggleRead", no()), 146.0),
                (Item::big("sync", "Sync", "ui.sync", no()), 89.0),
                (Item::big("blockSender", "Block", "junk.blockSender", no()), 99.0),
            ];
            let labelled = area.width() >= 820.0;
            for (item, preferred) in commands {
                let b = Button { item: &item, drops: Vec::new() };
                let natural = button_width(&b, labelled, label_width(ui, &t, &item), Sizes::of(&t));
                let width = if labelled { natural.max(preferred) } else { natural };
                if x + width + CONTROL <= right && overflow.is_empty() {
                    draw(app, ui, &t, &item, labelled, button_rect(x, y, width));
                    x += width;
                } else {
                    overflow.push(item);
                }
            }
        } else if !app.ui.ribbon_collapsed {
            // The very same descriptors as the other layouts, including compose, calendar,
            // contacts, tasks and attachment actions. Locale and available width drive overflow.
            let tab = describe(app);
            let rect = Rect::from_min_max(pos2(x, y - 18.0), pos2((right - CONTROL - 4.0).max(x), y + 18.0));
            simplified(app, ui, &t, &tab, rect);
            x = right - CONTROL;
        }
        let rect = button_rect(x.min(right - CONTROL), y, CONTROL);
        let res = ui.interact(rect, ui.scope_id().with("outlook_more"), Sense::click());
        let label = tl!("More commands");
        res.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        bg(ui, rect, &res, false, &t);
        icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(20.0, 20.0)), "more", t.icon, t.icon);
        if home {
            app.hit.add("ribbonMore", 0, rect);
        }
        app.hit.add("outlookToolbarMenu", 0, rect);
        ribbon_popup(app, egui::Popup::menu(&res.on_hover_text(label)), |ui, app| {
            for item in &overflow {
                more_entries(ui, app, &Button { item, drops: Vec::new() });
            }
            if !overflow.is_empty() { ui.separator(); }
            mi(ui, app, "Undo", "edit.undo", no());
            mi(ui, app, "Redo", "edit.redo", no());
            mi(ui, app, "Search commands", "ui.dialog", json!({"name": "commands"}));
            ui.separator();
            for tab in tabs(app) {
                if tab == "File" {
                    mi(ui, app, "File", "ui.tab", json!({"tab": "File"}));
                } else {
                    let contents = describe_tab(app, tab);
                    ui.menu_button(tl!(tab), |ui| {
                        for group in &contents.groups {
                            ui.menu_button(tl!(group.title), |ui| group_entries(ui, app, group));
                        }
                    });
                }
            }
            ui.separator();
            submenu(ui, app, tl!("Ribbon Layout").to_string(), Menu::RibbonLayout);
            mi_check(ui, app, "Collapse the Ribbon", app.ui.ribbon_collapsed, "ui.collapseRibbon", no());
        });
    });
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
