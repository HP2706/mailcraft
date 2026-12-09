// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The work-plan button above each working day of the modern time grid.
use super::*;

pub(super) fn pin(app: &mut MailApp, ui: &mut Ui, cell: Rect, day: Date, calendar: Id, ink: Color32) {
    let t = Tokens::get(ui.ctx());
    let rect = Rect::from_min_size(pos2(cell.right() - 26.0, cell.top() + 1.0), vec2(23.0, 24.0));
    let button = ui.interact(rect, ui.scope_id().with(("work-plan", calendar, day)), Sense::click());
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Your work plan")));
    if let Ok(key) = u64::try_from(day.to_days()) {
        app.hit.add("workLocation", key, rect);
    }
    if button.hovered() {
        ui.painter().rect_filled(rect, 5.0, t.hover);
    }
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(20.0, 20.0)), "addLocation", ink, ink);
    let response = button.on_hover_text(tl!("Your work plan"));
    egui::Popup::menu(&response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(270.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tl!("Your work plan")).font(semibold(15.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (gear, response) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                let label = tl!("Work hours and location settings");
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                app.hit.add("workPlanSettings", 0, gear);
                icons::paint(ui.painter(), gear.shrink(4.0), "settings", t.icon, t.accent);
                if response.on_hover_text(label).clicked() {
                    let _ = app.run("ui.backstage", json!({"page":"settings/work-schedule", "value":true}));
                    ui.close();
                }
            });
        });
        ui.separator();
        ui.label(egui::RichText::new(crate::dates::weekday_month_day_long(day)).font(semibold(13.0)));
        let hours = calendar_settings::work_hours(&app.session);
        let time = |minutes: i64| crate::dates::time((minutes / 60 % 24) as u8, (minutes % 60) as u8, app.session.prefs.twelve_hour);
        ui.horizontal(|ui| {
            ui.label(format!("{} – {}", time(hours.start), time(hours.end)));
            let menu = ui.menu_button(tl!("None set"), |ui| {
                ui.label(tl!("Work location is unavailable for this account."));
            });
            app.hit.add("workPlanLocation", 0, menu.response.rect);
        });
    });
}
