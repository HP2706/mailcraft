// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn the_two_calendar_layouts_expose_their_own_hour_and_date_geometry() {
    let mut rig = Rig::sample();
    for (mode, hour_height, all_day_height, has_zone) in [("outlook", 80.0, 44.0, true), ("classic", 48.0, 25.0, false)] {
        rig.run("ui.ribbonMode", json!({"value": mode}));
        rig.run("view.week", json!({}));
        let zones: Zones = rig.ctx.data(|data| data.get_temp(egui::Id::unique(ZONES_ID))).unwrap();
        assert_eq!(zones.hours.unwrap().scale.hour_h, hour_height);
        assert_eq!(zones.all_day.unwrap().1.height(), all_day_height);
        assert_eq!(rig.app.hit.rect("zoneLabel", 1).is_some(), has_zone);
    }
}

#[test]
fn the_modern_sample_keeps_explicit_week_and_clock_choices() {
    let mut rig = Rig::sample();
    rig.app.services.system_time_locale = Some("en-US".to_string());
    rig.app.services.outlook_calendar_sample = true;
    rig.run("ui.ribbonMode", json!({"value": "outlook"}));
    assert_eq!((rig.app.session.prefs.week_start, rig.app.session.prefs.twelve_hour), (Weekday::Mon, false));
    assert_eq!(rig.app.session.date_region.as_deref(), Some("US"));
    rig.run("ui.ribbonMode", json!({"value":"classic"}));
    assert_eq!((rig.app.session.prefs.week_start, rig.app.session.prefs.twelve_hour), (Weekday::Sun, true));
    rig.app.session.prefs.week_start_chosen = Some(true);
    rig.app.session.prefs.clock_chosen = Some(true);
    rig.run("ui.ribbonMode", json!({"value":"outlook"}));
    assert_eq!((rig.app.session.prefs.week_start, rig.app.session.prefs.twelve_hour), (Weekday::Sun, true));
}
