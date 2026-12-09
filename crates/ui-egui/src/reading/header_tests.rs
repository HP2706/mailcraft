// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the message header shares its row between the sender's name, address, tag and date (#630).

use super::header_date_on_own_line;

#[test]
fn a_very_narrow_row_puts_the_date_on_its_own_line() {
    assert!(header_date_on_own_line(250.0, 130.0));
    assert!(!header_date_on_own_line(600.0, 130.0));
}

/// (#630) At a narrow width the name, the address, the External tag and the date are drawn
/// apart, never over one another.
#[test]
fn a_narrow_pane_draws_the_sender_the_tag_and_the_date_apart() {
    use egui_kittest::kittest::Queryable as _;
    let email = "newsletter.monthly.updates@harborbooks-and-stationery.example";
    for width in [960.0, 1060.0, 1280.0] {
        let mut m = super::tests::web_message(0, email, "Long", &[]);
        m.from = mailcraft_model::Address::new("Harbor Books and Stationery Supplies", email);
        let (app, ids) = super::tests::app_with(vec![m]);
        let mut harness = super::tests::window(app, (width, 800.0));
        super::tests::select(&mut harness, ids[0]);
        harness.run_steps(3);
        let tag = harness.state().hit.rect("externalTag", ids[0]).expect("the External tag is shown");
        let name = harness.get_by_label_contains("Harbor Books").rect();
        let address = harness.get_by_label_contains("<newsletter").rect();
        let date = harness.get_by_label_contains("2026").rect();
        let parts = [("name", name), ("address", address), ("tag", tag), ("date", date)];
        for (i, (a, ra)) in parts.iter().enumerate() {
            for (b, rb) in &parts[i + 1..] {
                assert!(!ra.shrink(0.5).intersects(rb.shrink(0.5)), "{width}: {a} {ra:?} over {b} {rb:?}");
            }
        }
    }
}

/// A short sender name keeps its width when the address needs a separate line.
#[test]
fn a_compact_pane_gives_the_address_its_own_line() {
    use egui_kittest::kittest::Queryable as _;

    let email = "maya.okafor@long-name.example";
    let mut message = super::tests::web_message(0, email, "Sender details", &[]);
    message.from = mailcraft_model::Address::new("Maya Okafor", email);
    let (app, ids) = super::tests::app_with(vec![message]);
    let mut h = super::tests::window(app, (1280.0, 800.0));
    super::tests::select(&mut h, ids[0]);
    let name = |h: &egui_kittest::Harness<'static, crate::MailApp>| h.get_by_label("Maya Okafor").rect();
    let wide = name(&h);
    let address = h.get_by_label("<maya.okafor@long-name.example>").rect();
    assert!((wide.center().y - address.center().y).abs() <= 1.0 && (wide.height() - address.height()).abs() <= 1.0);
    h.set_size(egui::vec2(850.0, 700.0));
    h.run_steps(5);
    let narrow = name(&h);
    let address = h.get_by_label("<maya.okafor@long-name.example>").rect();
    assert!((wide.width() - narrow.width()).abs() < 1.0, "{wide:?} → {narrow:?}");
    assert!(address.min.y >= narrow.max.y - 0.5, "{narrow:?} and {address:?}");
}

#[test]
fn reading_actions_keep_their_labels_on_narrow_and_wide_panes() {
    use egui_kittest::kittest::Queryable as _;
    for width in [960.0, 1600.0] {
        let message = super::tests::web_message(0, "sender@example.org", "A readable subject", &[]);
        let (app, ids) = super::tests::app_with(vec![message]);
        let mut h = super::tests::window(app, (width, 800.0));
        super::tests::select(&mut h, ids[0]);
        h.run_steps(3);
        let react = h.state().hit.rect("react", ids[0]).expect("the reading pane is visible");
        let actions: Vec<_> = super::pane_actions(true)
            .iter()
            .map(|(_, label, _)| {
                h.get_all_by_role_and_label(egui::accesskit::Role::Button, tl!(label))
                    .map(|node| node.rect())
                    .min_by(|a, b| (a.center().y - react.center().y).abs().total_cmp(&(b.center().y - react.center().y).abs()))
                    .expect("labeled message action")
            })
            .collect();
        for (index, rect) in actions.iter().enumerate() {
            assert!(rect.right() <= width && rect.width() > 30.0);
            assert!(!rect.intersects(react));
            assert!(actions[index + 1..].iter().all(|other| !rect.intersects(*other)));
        }
    }
}

#[test]
fn reading_actions_share_a_short_subject_row_and_follow_a_long_subject() {
    use egui_kittest::kittest::Queryable as _;
    for dark in [false, true] {
        for (width, subject, below) in [
            (1600.0, "Short subject", false),
            (960.0, "A longer subject that requires room above the labeled reply and forwarding actions", true),
            (1600.0, &"Long subject ".repeat(44), true),
        ] {
            let message = super::tests::web_message(0, "sender@example.org", subject, &[]);
            let (mut app, ids) = super::tests::app_with(vec![message]);
            app.execute("ui.theme", serde_json::json!({"value": if dark { "dark" } else { "light" }})).unwrap();
            let mut h = super::tests::window(app, (width, 800.0));
            super::tests::select(&mut h, ids[0]);
            h.run_steps(3);
            let subject_rect = h.get_by_label(subject).rect();
            let action = h.state().hit.rect("react", ids[0]).unwrap();
            let mut controls = vec![action];
            controls.extend(super::pane_actions(true).iter().map(|(_, label, _)| {
                h.get_all_by_role_and_label(egui::accesskit::Role::Button, tl!(label))
                    .map(|node| node.rect())
                    .min_by(|a, b| (a.center().y - action.center().y).abs().total_cmp(&(b.center().y - action.center().y).abs()))
                    .expect("a labeled reading action")
            }));
            for (index, rect) in controls.iter().enumerate() {
                assert!(rect.left() >= subject_rect.left() && rect.right() <= width, "{width}: {rect:?}");
                assert!(controls[index + 1..].iter().all(|other| !rect.shrink(0.5).intersects(other.shrink(0.5))));
            }
            if below {
                assert!(action.top() >= subject_rect.bottom(), "{subject_rect:?} {action:?}");
            } else {
                assert!(action.center().y >= subject_rect.top() && action.center().y <= subject_rect.bottom(), "{subject_rect:?} {action:?}");
            }
        }
    }
}

#[test]
fn the_reading_lights_change_the_message_background_and_compact_actions_reply_to_the_displayed_message() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;
    use mailcraft_engine::ComposeMode;
    use serde_json::json;

    for (label, mode) in [("Reply", ComposeMode::Reply), ("Reply All", ComposeMode::ReplyAll), ("Forward", ComposeMode::Forward)] {
        let mut message = super::tests::web_message(0, "sender@example.org", "Project review", &[]);
        message.message_id = "<project-review@example.org>".into();
        message.cc.push(mailcraft_model::Address::new("Taylor", "taylor@example.org"));
        let (mut app, ids) = super::tests::app_with(vec![message]);
        app.execute("ui.theme", json!({"value": "dark"})).unwrap();
        let mut h = super::tests::window(app, (1512.0, 949.0));
        let id = ids[0];
        super::tests::select(&mut h, id);
        let react = h.state().hit.rect("react", id).unwrap();
        let lights = h.get_by_role_and_label(Role::Button, "Switch to light background");
        assert!(lights.rect().right() <= react.left());
        lights.click();
        h.run_steps(3);
        assert!(super::view::on_light_page(h.state(), super::Place::Pane));
        h.get_by_role_and_label(Role::Button, "Switch to dark background").click();
        h.run_steps(3);
        assert!(!super::view::on_light_page(h.state(), super::Place::Pane));
        h.get_by_role_and_label(Role::Button, "React").click();
        h.run_steps(3);
        assert!(h.state().hit.rect("reaction-to", id).is_some());
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        let on_header = |r: egui::Rect| (r.center().y - react.center().y).abs() <= 1.0;
        assert!(h.query_all_by_role_and_label(Role::Button, "Delete").all(|b| !on_header(b.rect())));
        {
            let mut answers = h.get_all_by_role_and_label(Role::Button, label).filter(|b| on_header(b.rect()));
            let answer = answers.next().unwrap();
            assert!(answers.next().is_none());
            answer.click();
        }
        h.run_steps(3);
        let draft = h.state().session.all_composing().next().expect("the clicked answer opens a draft");
        assert_eq!((draft.mode, draft.source), (mode, Some(id)));
    }
}

#[test]
fn light_appearance_and_classic_headers_keep_their_own_actions() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;
    use serde_json::json;

    let message = super::tests::web_message(0, "sender@example.org", "Project review", &[]);
    let (mut app, ids) = super::tests::app_with(vec![message]);
    app.execute("ui.theme", json!({"value": "light"})).unwrap();
    let mut h = super::tests::window(app, (1512.0, 949.0));
    super::tests::select(&mut h, ids[0]);
    assert!(h.query_by_label("Switch to light background").is_none());
    h.state_mut().execute("ui.ribbonMode", json!({"value": "classic"})).unwrap();
    h.state_mut().execute("ui.theme", json!({"value": "dark"})).unwrap();
    h.run_steps(3);
    assert!(h.query_by_label("Switch to light background").is_none());
    let react = h.state().hit.rect("react", ids[0]).unwrap();
    assert!(h.get_all_by_role_and_label(Role::Button, "Delete").any(|b| (b.rect().center().y - react.center().y).abs() <= 1.0));
}
