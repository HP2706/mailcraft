// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mac-style controls for the event window hosted inside the browser.
use crate::{
    MailApp,
    theme::{Tokens, semibold},
};
use egui::{Align2, Color32, Context, Rect, Sense, Ui, pos2, vec2};

#[derive(Clone, Copy, Default, PartialEq)]
enum Size {
    #[default]
    Normal,
    Collapsed,
    Expanded,
    Restore,
}

#[derive(Clone, Default)]
pub(super) struct State {
    size: Size,
    normal: Option<Rect>,
}

impl State {
    pub(super) fn get(ctx: &Context, id: u64) -> Self {
        ctx.data(|d| d.get_temp(egui::Id::unique(("event-window-chrome", id)))).unwrap_or_default()
    }
    pub(super) fn collapsed(&self) -> bool {
        self.size == Size::Collapsed
    }
    pub(super) fn restore(&mut self) {
        self.size = Size::Restore;
    }
    pub(super) fn place<'a>(&mut self, inner: egui::Window<'a>, screen: Rect) -> egui::Window<'a> {
        let bounds = screen.shrink(8.0);
        let size = vec2(917.0_f32.min(bounds.width()), 869.0_f32.min(bounds.height()));
        let default = Rect::from_center_size(bounds.center(), size);
        let inner = inner.title_bar(false).constrain_to(bounds).default_rect(default).min_size(vec2(320.0, 200.0).min(size)).max_size(bounds.size());
        match self.size {
            Size::Normal => inner.resizable(true),
            Size::Collapsed => {
                let old = self.normal.unwrap_or(default);
                inner.fixed_size(vec2(old.width().min(bounds.width()), 52.0)).current_pos(old.min)
            }
            Size::Expanded => inner.fixed_rect(bounds),
            Size::Restore => {
                self.size = Size::Normal;
                inner.fixed_rect(self.normal.unwrap_or(default))
            }
        }
    }
    pub(super) fn title_bar(&mut self, app: &mut MailApp, ui: &mut Ui, id: u64, title: &str) -> bool {
        let t = Tokens::get(ui.ctx());
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
        app.hit.add("editorTitleBar", id, bar);
        ui.painter().rect_filled(
            bar,
            egui::CornerRadius { nw: 9, ne: 9, sw: 0, se: 0 },
            if t.dark { Color32::from_gray(20) } else { Color32::from_gray(249) },
        );
        let mut close = false;
        for (i, (label, kind, fill)) in [
            (tl!("Close"), "editorClose", Color32::from_rgb(255, 95, 87)),
            (tl!("Minimize"), "editorMinimize", Color32::from_rgb(255, 189, 46)),
            (tl!("Zoom"), "editorZoom", Color32::from_rgb(40, 200, 64)),
        ]
        .into_iter()
        .enumerate()
        {
            let at = pos2(bar.left() + 25.0 + 23.0 * i as f32, bar.center().y);
            let r = Rect::from_center_size(at, vec2(19.0, 20.0));
            let button = ui.interact(r, ui.scope_id().with((kind, id)), Sense::click());
            app.hit.add(kind, id, r);
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            ui.painter().circle_filled(at, 7.0, fill);
            if button.hovered() {
                ui.painter().text(at, Align2::CENTER_CENTER, ["×", "−", "+"][i], semibold(11.0), Color32::from_gray(48));
            }
            if button.on_hover_text(label).clicked() {
                match i {
                    0 => close = true,
                    1 => self.size = if self.collapsed() { Size::Restore } else { Size::Collapsed },
                    _ => self.size = if self.size == Size::Expanded { Size::Restore } else { Size::Expanded },
                }
                ui.ctx().request_repaint();
            }
        }
        let text = ui.painter().with_clip_rect(Rect::from_min_max(pos2(bar.left() + 100.0, bar.top()), pos2(bar.right() - 35.0, bar.bottom())));
        text.text(bar.center(), Align2::CENTER_CENTER, title, semibold(13.0), t.text);
        close
    }
    pub(super) fn keep(&mut self, ctx: &Context, id: u64, rect: Rect) {
        if self.size == Size::Normal && rect.height() > 70.0 {
            self.normal = Some(rect);
        }
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("event-window-chrome", id)), self.clone()));
    }
}
