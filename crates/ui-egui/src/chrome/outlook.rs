// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The full-width title strip. AppKit supplies its own window controls on macOS.

use super::*;

pub(super) fn show(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    egui::Panel::top("title_bar").exact_size(52.0).show_separator_line(false).frame(egui::Frame::NONE.fill(t.title_bar)).show(ui, |ui| {
        let area = ui.max_rect();
        drag_title(ui, area);
        // Keep the search on the window's centre line, including on macOS where the traffic
        // lights occupy the left edge. Drop utilities into the toolbar menu as space runs out.
        let left = if app.integrated_titlebar { MAC_CONTENT_LEFT + 8.0 } else { 8.0 };
        let buttons = if area.width() >= 660.0 {
            3
        } else if area.width() >= 480.0 {
            1
        } else {
            0
        };
        let inset = left.max(8.0 + buttons as f32 * 40.0);
        let width = (area.width() * 0.4).clamp(240.0, 605.0).min(area.width() - 2.0 * inset);
        app.search_box_shown = width >= 200.0;
        if app.search_box_shown {
            search_box(app, ui, Rect::from_center_size(area.center(), vec2(width, 36.0)));
        }
        let commands =
            [("view.reminders", tl!("Reminders"), "bell"), ("help.whatsNew", tl!("What's New"), "announcement"), ("ui.myDay", tl!("My Day"), "day")];
        for (index, (id, label, icon)) in commands.iter().take(buttons).enumerate() {
            let center = pos2(area.right() - 24.0 - 40.0 * index as f32, area.center().y);
            let rect = Rect::from_center_size(center, vec2(36.0, 36.0));
            if *id == "ui.myDay" {
                app.hit.add("myDay", 0, rect);
            }
            let enabled = app.enabled(id);

            let res = ui.interact(rect, ui.scope_id().with(id), Sense::click());
            res.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, *label));
            crate::widgets::bg(ui, rect, &res, *id == "ui.myDay" && app.ui.my_day_open, &t);
            let ink = if enabled { t.text } else { t.text_disabled };
            icons::paint(ui.painter(), Rect::from_center_size(center, vec2(19.0, 19.0)), icon, ink, ink);
            if res.on_hover_text(*label).clicked() && enabled {
                let _ = app.run(id, json!({}));
            }
        }
    });
}
