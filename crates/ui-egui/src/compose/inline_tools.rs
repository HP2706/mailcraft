// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Controls shown inside an inline draft. The format buttons share the rich-text ribbon items,
//! including selection state, keyboard handling, available fonts and plain-text restrictions.

use egui::{Align2, Rect, Sense, Ui, pos2, vec2};
use serde_json::json;

use crate::MailApp;
use crate::ribbon::{self, Menu};
use crate::theme::{Tokens, regular};

/// Reserve the trailing end of To for the optional Cc and Bcc fields. The address editor
/// keeps the rest, and the ribbon's Show Fields commands remain available in very small panes.
pub(super) fn copy_fields(app: &mut MailApp, ui: &mut Ui, mut field: Rect) -> Rect {
    let Some(c) = app.session.compose.as_ref() else { return field };
    let choices = [(tl!("Bcc"), "ui.showBcc", !app.ui.show_bcc && c.bcc.is_empty()), (tl!("Cc"), "ui.showCc", !app.ui.show_cc && c.cc.is_empty())];
    let t = Tokens::get(ui.ctx());
    for (name, command, hidden) in choices {
        if !hidden {
            continue;
        }
        let width = crate::theme::text_width(ui.painter(), name, &regular(12.0), 0.0, t.text) + 10.0;
        if field.width() - width < 72.0 {
            continue;
        }
        let button = Rect::from_min_max(pos2(field.right() - width, field.top()), field.max);
        field.max.x = button.left() - 3.0;
        let response = ui.interact(button, ui.scope_id().with(command), Sense::click());
        if response.hovered() || response.has_focus() {
            ui.painter().rect_filled(button, 6.0, t.hover);
        }
        ui.painter().text(button.center(), Align2::CENTER_CENTER, name, regular(12.0), t.text);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        if response.clicked() {
            let _ = app.execute(command, json!({"value": true}));
        }
    }
    field
}

pub(super) fn format_bar(app: &mut MailApp, ui: &mut Ui) {
    let tab = ribbon::describe_tab(app, "Format Text");
    let keys = [
        "font",
        "fontSize",
        "fontColor",
        "format.bold",
        "format.italic",
        "format.underline",
        "highlight",
        "format.bullets",
        "format.numbering",
        "format.alignLeft",
        "format.alignCenter",
        "format.alignRight",
        "format.outdent",
        "format.indent",
    ];
    let t = Tokens::get(ui.ctx());
    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 4)).show(ui, |ui| {
        let bar = ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            let wide = ui.available_width() >= 420.0;
            for key in keys {
                let Some(item) = tab.items().find(|item| item.key == key) else { continue };
                match item.menu {
                    Some(Menu::Font) => ribbon::classic_picker(app, ui, item, Menu::Font, if wide { 100.0 } else { 72.0 }, "composeFormat"),
                    Some(Menu::FontSize) => ribbon::classic_picker(app, ui, item, Menu::FontSize, 44.0, "composeFormat"),
                    _ => ribbon::classic_small(app, ui, item, false, Some(24.0), "composeFormat"),
                }
            }
        });
        app.hit.add("composeFormatBar", 0, bar.response.rect);
        if t.high_contrast {
            ui.separator();
        }
    });
}
