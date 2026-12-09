// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mail toolbar editing. Both the editor and the command strip use the same descriptors.

use super::*;

const DEFAULT_COUNT: usize = 7;

pub(super) fn catalog(app: &MailApp, include_options: bool) -> Vec<(Item, f32)> {
    let read = !app.session.sel.messages.iter().any(|id| app.session.mailbox.message(*id).is_some_and(|m| !m.read));
    let mut flag = Item::big("flag", "Flag", "mail.toggleFlag", no());
    flag.menu = Some(Menu::FollowUp);
    let mut commands = vec![
        (Item::big("delete", "Delete", "mail.delete", no()), 104.0),
        (Item::big("archive", "Archive", "mail.archive", no()), 110.0),
        (Item::big_menu("moveMessages", "move", "Move", "Move to Folder", Menu::MoveMessages), 99.0),
        (flag, 112.0),
        (Item::big(if read { "markUnread" } else { "markRead" }, if read { "Mark Unread" } else { "Mark Read" }, "mail.toggleRead", no()), 146.0),
        (Item::big("sync", "Sync", "ui.sync", no()), 89.0),
        (Item::big("blockSender", "Block", "junk.blockSender", no()), 99.0),
    ];
    if include_options {
        // Keep the command parameters, menus, enabled rules and checkmarks of Mail's ribbon.
        // New Mail and the two pane switches are fixed shell controls.
        for item in home_mail(app).groups.into_iter().flat_map(|group| group.items) {
            if item.key == "mail.new" || item.key == "followUp" || commands.iter().any(|(listed, _)| listed.key == item.key) {
                continue;
            }
            commands.push((item, 0.0));
        }
    }
    commands
}

/// Keep known commands once, in the owner's order. An empty customized strip is valid.
pub(super) fn order<'a>(commands: &'a [(Item, f32)], saved: Option<&[String]>) -> Vec<&'a (Item, f32)> {
    let Some(keys) = saved else { return commands.iter().take(DEFAULT_COUNT).collect() };
    let mut ordered: Vec<&(Item, f32)> = Vec::new();
    for key in keys {
        if let Some(choice) = commands.iter().find(|(item, _)| item.key == key)
            && !ordered.iter().any(|(item, _)| item.key == key)
        {
            ordered.push(choice);
        }
    }
    ordered
}

#[derive(Clone, Copy)]
struct ToolbarDrag(&'static str);

fn tile(app: &mut MailApp, ui: &mut Ui, item: &Item, selected: bool) -> Rect {
    let t = Tokens::get(ui.ctx());
    let name = item.name();
    let width = crate::theme::text_width(ui.painter(), &name, &regular(13.0), 0.0, t.text) + 42.0;
    let id = ui.scope_id().with(("toolbar-choice", item.key));
    // Reserving the chip directly in the wrapping parent lets it start a new line.
    // The DnD helper creates its own scope, whose width isn't known to its parent beforehand.
    let (slot, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    let mut tile_ui = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(slot).layout(egui::Layout::top_down(egui::Align::Min)));
    let row = tile_ui.dnd_drag_source(id, ToolbarDrag(item.key), |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
        let wiggle = if selected && crate::motion::fade(ui, 1.0) > 0.0 && !egui::DragAndDrop::has_any_payload(ui.ctx()) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(45));
            ui.input(|i| (i.time * 14.0 + (hit_id(item.key) % 8) as f64).sin()) as f32 * 0.75
        } else {
            0.0
        };
        let face = rect.translate(vec2(0.0, wiggle));
        ui.painter().rect_filled(face, 7.0, t.pill_quiet);
        icons::paint(ui.painter(), Rect::from_center_size(pos2(face.left() + 15.0, face.center().y), vec2(17.0, 17.0)), item.icon, t.icon, t.icon);
        ui.painter().text(pos2(face.left() + 29.0, face.center().y), Align2::LEFT_CENTER, &name, regular(13.0), t.text);
    });
    row.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    let visible = row.response.rect.intersect(ui.clip_rect());
    if visible.is_positive() {
        app.hit.add(if selected { "toolbarCurrent" } else { "toolbarOption" }, hit_id(item.key), visible);
    }
    row.response.rect
}

/// Overlay the editable command row at the top of the window, with the Email Options sheet
/// directly beneath it. The draft stays separate from saved preferences until Done is pressed.
pub(super) fn editor(app: &mut MailApp, parent: &Ui, bar: Rect) {
    let Some(mut draft) = app.toolbar_editor.take() else { return };
    let choices = catalog(app, true);
    let ctx = parent.ctx();
    let t = Tokens::get(ctx);
    let id = egui::Id::unique("outlook_toolbar_editor");
    let offset = bar.min - ctx.content_rect().min;
    let area = egui::Modal::default_area(id).anchor(Align2::LEFT_TOP, offset);
    let mut done = false;
    let modal = egui::Modal::new(id).area(area).frame(egui::Frame::popup(parent.style()).fill(t.surface).inner_margin(10)).show(ctx, |ui| {
        let editor_width = (bar.width() - 20.0).max(64.0);
        ui.set_width(editor_width);
        let drag = egui::DragAndDrop::payload::<ToolbarDrag>(ctx);
        let mut slots = Vec::new();
        let scroll = egui::ScrollArea::horizontal().id_salt("toolbar-edit-row").auto_shrink([false, true]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(34.0);
                for key in &draft {
                    if let Some((item, _)) = choices.iter().find(|(item, _)| item.key == *key) {
                        slots.push((item.key, tile(app, ui, item, true)));
                    }
                }
            });
        });
        let band = Rect::from_min_size(scroll.inner_rect.min, vec2(scroll.inner_rect.width().min(editor_width), 34.0));
        app.hit.add("toolbarDrop", 0, band);
        let pointer = ctx.pointer_interact_pos();
        if let (Some(drag), Some(pos)) = (&drag, pointer.filter(|p| band.contains(*p))) {
            let before = slots.iter().find(|(_, r)| pos.x < r.center().x);
            let marker = before.map(|(_, r)| r.left() - 2.0).or_else(|| slots.last().map(|(_, r)| r.right() + 2.0)).unwrap_or(band.left() + 1.0);
            let marker = marker.clamp(band.left(), band.right());
            ui.painter().line_segment([pos2(marker, band.top() + 2.0), pos2(marker, band.bottom() - 2.0)], Stroke::new(2.0, t.accent));
            if ctx.input(|i| i.pointer.any_released()) {
                let key = drag.0;
                let before_key = before.map(|(k, _)| *k);
                if before_key != Some(key) {
                    draft.retain(|k| *k != key);
                    let at = before_key.and_then(|k| draft.iter().position(|v| *v == k)).unwrap_or(draft.len());
                    draft.insert(at, key);
                }
            }
        }
        ui.separator();
        let options = ui
            .vertical(|ui| {
                ui.heading(tl!("Email Options"));
                ui.label(tl!("Drag commands to or from the toolbar."));
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .id_salt("toolbar-edit-options")
                    .max_height((ctx.content_rect().height() - 190.0).clamp(60.0, 280.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().min(editor_width));
                        ui.horizontal_wrapped(|ui| {
                            for (item, _) in &choices {
                                if !draft.contains(&item.key) {
                                    tile(app, ui, item, false);
                                }
                            }
                        });
                    });
                ui.add_space(8.0);
            })
            .response
            .rect;
        app.hit.add("toolbarOptions", 0, options);
        if let Some(drag) = drag
            && pointer.is_some_and(|p| options.contains(p))
            && ctx.input(|i| i.pointer.any_released())
        {
            draft.retain(|k| *k != drag.0);
        }
        ui.separator();
        let (footer, _) = ui.allocate_exact_size(vec2(editor_width, 30.0), Sense::hover());
        let restore_width = crate::theme::text_width(ui.painter(), tl!("Restore Defaults"), &regular(13.0), 0.0, t.text) + 20.0;
        let rtl = crate::rtl::is_rtl();
        let action_rect = |leading: bool, width: f32| {
            let width = width.min(footer.width() / 2.0);
            let x = if leading != rtl { footer.left() } else { footer.right() - width };
            Rect::from_min_size(pos2(x, footer.top()), vec2(width, footer.height()))
        };
        let restore = ui.put(action_rect(true, restore_width), egui::Button::new(tl!("Restore Defaults")));
        app.hit.add("toolbarRestore", 0, restore.rect);
        if restore.clicked() {
            draft = choices.iter().take(DEFAULT_COUNT).map(|(item, _)| item.key).collect();
        }
        let finish = ui.put(action_rect(false, 68.0), egui::Button::new(tl!("Done")));
        app.hit.add("toolbarDone", 0, finish.rect);
        done = finish.clicked();
    });
    if done {
        let default = choices.iter().take(DEFAULT_COUNT).map(|(item, _)| item.key);
        app.ui.outlook_toolbar = (!draft.iter().copied().eq(default)).then(|| draft.into_iter().map(str::to_owned).collect());
    } else if !modal.backdrop_response.clicked() && !crate::keys::take_escape_any(ctx, modal.response.layer_id) {
        app.toolbar_editor = Some(draft);
    }
}

#[cfg(test)]
#[path = "customize_tests.rs"]
mod tests;
