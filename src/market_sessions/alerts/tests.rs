use super::MarketSessionAlerts;
use chrono::{DateTime, Utc};

fn ms(instant: &str) -> u64 {
    instant
        .parse::<DateTime<Utc>>()
        .expect("test timestamp")
        .timestamp_millis() as u64
}

#[test]
fn each_market_open_and_close_gets_two_reminders() {
    for (time, market, action, local) in [
        ("2026-05-18T00:00:00Z", "Tokyo", "opens", "09:00 JST"),
        ("2026-05-18T06:30:00Z", "Tokyo", "closes", "15:30 JST"),
        ("2026-05-18T07:00:00Z", "London", "opens", "08:00 BST"),
        ("2026-05-18T15:30:00Z", "London", "closes", "16:30 BST"),
        ("2026-05-18T13:30:00Z", "New York", "opens", "09:30 EDT"),
        ("2026-05-18T20:00:00Z", "New York", "closes", "16:00 EDT"),
    ] {
        let bell = ms(time);
        let mut alerts = MarketSessionAlerts::new(true, bell - 360_000);
        assert!(alerts.take_due(bell - 300_001).is_empty());
        assert_eq!(
            alerts.take_due(bell - 300_000),
            [format!("{market} {action} in 5 minutes ({local})")]
        );
        assert!(alerts.take_due(bell - 299_000).is_empty());
        assert!(alerts.take_due(bell - 240_000).is_empty());
        assert_eq!(
            alerts.take_due(bell - 59_420),
            [format!("{market} {action} in 1 minute ({local})")]
        );
        assert!(alerts.take_due(bell).is_empty());
    }
}

#[test]
fn holidays_weekends_lunch_and_unavailable_calendars_stay_quiet() {
    for instant in [
        "2026-05-03T23:55:00Z", // Tokyo holiday on Monday local time
        "2026-05-17T06:59:00Z", // London Sunday
        "2026-05-18T02:25:00Z", // Tokyo lunch
        "2026-11-26T14:25:00Z", // New York Thanksgiving
        "2026-11-27T20:59:00Z", // Already closed early
        "2036-01-02T14:25:00Z", // Beyond bundled calendar
    ] {
        let now = ms(instant);
        assert!(
            MarketSessionAlerts::new(true, now - 1000)
                .take_due(now)
                .is_empty(),
            "{instant}"
        );
    }
}

#[test]
fn early_closes_and_winter_offsets_follow_the_exchange_calendar() {
    let mut alerts = MarketSessionAlerts::new(true, ms("2026-11-27T14:00:00Z"));
    assert_eq!(
        alerts.take_due(ms("2026-11-27T14:25:00Z")),
        ["New York opens in 5 minutes (09:30 EST)"]
    );
    assert_eq!(
        alerts.take_due(ms("2026-11-27T17:59:00Z")),
        ["New York closes in 1 minute (13:00 EST)"]
    );
    assert_eq!(
        alerts.take_due(ms("2026-12-24T12:25:00Z")),
        ["London closes in 5 minutes (12:30 GMT)"]
    );
}

#[test]
fn toggling_restarting_and_repeated_ticks_do_not_replay_alerts() {
    let five = ms("2026-05-18T13:25:00Z");
    let mut alerts = MarketSessionAlerts::new(false, five - 1);
    assert!(alerts.take_due(five).is_empty());
    alerts.enabled = true;
    assert!(alerts.take_due(five + 1000).is_empty());
    let one = five + 240_000;
    assert_eq!(alerts.take_due(one).len(), 1);
    assert!(alerts.take_due(one + 1000).is_empty());
    assert!(alerts.take_due(one - 1000).is_empty());
    assert!(alerts.take_due(one).is_empty());
    assert!(
        MarketSessionAlerts::new(true, one)
            .take_due(one + 1000)
            .is_empty()
    );
}

#[test]
fn waking_late_skips_stale_reminders_but_keeps_the_next_one() {
    let mut alerts = MarketSessionAlerts::new(true, ms("2026-05-18T13:00:00Z"));
    assert!(alerts.take_due(ms("2026-05-18T13:25:45Z")).is_empty());
    assert_eq!(alerts.take_due(ms("2026-05-18T13:29:02Z")).len(), 1);
}
