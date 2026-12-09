// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;

struct Swatch {
    label: &'static str,
    light: [u8; 3],
    dark: [u8; 3],
}

const COLORS: [Swatch; 6] = [
    Swatch { label: "Default theme Blue", light: [4, 71, 127], dark: [6, 80, 144] },
    Swatch { label: "Purple theme", light: [152, 1, 250], dark: [170, 54, 250] },
    Swatch { label: "Pink theme", light: [254, 72, 163], dark: [255, 73, 164] },
    Swatch { label: "Orange theme", light: [247, 74, 33], dark: [255, 93, 54] },
    Swatch { label: "Red theme", light: [229, 2, 70], dark: [249, 32, 92] },
    Swatch { label: "Green theme", light: [38, 165, 115], dark: [53, 190, 136] },
];

fn rgb([r, g, b]: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(r, g, b)
}

/// A schematic preview of the selected appearance. The same preference drives the mailbox,
/// the sample title bar and the selected mail row.
fn preview(ui: &mut Ui, t: &Tokens) {
    ui.vertical_centered(|ui| {
        let w = ui.available_width().min(244.0);
        let scale = w / 244.0;
        let (r, resp) = ui.allocate_exact_size(vec2(w, 140.0 * scale), Sense::hover());
        let paint = ui.painter();
        let tile = |x: f32, y: f32, width: f32, height: f32, radius: f32, color| {
            paint.rect_filled(Rect::from_min_size(r.min + vec2(x, y) * scale, vec2(width, height) * scale), radius * scale, color);
        };
        let face = gray(t.dark, 239, 54);
        let pane = gray(t.dark, 255, 45);
        let mark = gray(t.dark, 209, 22);
        let chrome = if t.dark { pane } else { t.accent };
        tile(0.0, 0.0, 244.0, 140.0, 11.0, face);
        tile(0.0, 0.0, 244.0, 16.0, 11.0, chrome);
        tile(0.0, 8.0, 244.0, 8.0, 0.0, chrome);
        tile(80.0, 4.0, 84.0, 9.0, 5.0, if t.dark { gray(true, 0, 64) } else { chrome.lerp_to_gamma(egui::Color32::WHITE, 0.22) });
        for (x, w) in [(58., 20.), (80., 20.), (102., 20.), (124., 20.)] {
            tile(x, 21., w, 8., 4., mark);
        }
        for i in 0..6 {
            let y = 20.0 + i as f32 * 14.0;
            let color = if i == 1 { t.accent } else { mark };
            tile(4., y, 10., 10., 5., color);
            tile(17., y + 1., if i % 2 == 0 { 28. } else { 19. }, 8., 4., mark);
        }
        for (x, w) in [(48., 48.), (100., 90.), (194., 46.)] {
            tile(x, 33., w, 103., 7., pane);
        }
        for i in 0..5 {
            tile(48., 42. + 16. * i as f32, 48., 1., 0., face);
        }
        tile(48., 57., 48., 17., 0., pane.lerp_to_gamma(t.accent, if t.dark { 0.35 } else { 0.20 }));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, tl!("Appearance preview")));
    });
}

pub(super) fn show(app: &mut MailApp, ui: &mut Ui, t: &Tokens) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(tl!("Profile"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(tl!("All Accounts"));
            });
        });
    });
    ui.add_space(22.0);
    preview(ui, t);
    ui.add_space(26.0);
    card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(tl!("Appearance"));
            let choices = [crate::theme::Appearance::Light, crate::theme::Appearance::Dark, crate::theme::Appearance::System];
            ui.add_space((ui.available_width() - 237.0).max(0.0));
            for theme in choices {
                if ui
                    .radio(app.ui.theme == theme, if theme == crate::theme::Appearance::System { tl!("System") } else { tl!(theme.label()) })
                    .clicked()
                {
                    let _ = app.run("ui.theme", json!({"value":theme.code()}));
                }
            }
        });
    });
    section(ui, tl!("Colors"));
    let width = ((ui.available_width() - 5.0 * 10.0) / 6.0).clamp(28.0, 74.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        for (index, swatch) in COLORS.iter().enumerate() {
            let chosen = if index == 0 {
                app.ui.accent == crate::theme::Accent::Blue
            } else {
                app.ui.accent == crate::theme::Accent::Custom && app.ui.custom_accent == Some(rgb(swatch.light))
            };
            let (r, resp) = ui.allocate_exact_size(vec2(width, 42.0), Sense::click());
            ui.painter().rect_filled(r, 9, rgb(if t.dark { swatch.dark } else { swatch.light }));
            if chosen {
                let c = r.center();
                ui.painter().add(egui::Shape::line(
                    vec![c + vec2(-7.0, 0.0), c + vec2(-2.5, 4.0), c + vec2(7.5, -5.5)],
                    Stroke::new(1.6, egui::Color32::WHITE),
                ));
            }
            if resp.has_focus() {
                ui.painter().rect_stroke(r, 9, Stroke::new(1.0, t.focus_ring), egui::StrokeKind::Outside);
            }
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, tl!(swatch.label)));
            if resp.on_hover_text(tl!(swatch.label)).clicked() {
                let params = if index == 0 { json!({"accent":"blue"}) } else { json!({"accent":"custom","color":swatch.light}) };
                let _ = app.run("ui.accent", params);
            }
        }
    });
    light_message_option(app, ui);
}
