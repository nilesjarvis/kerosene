use super::{
    default_config_value, json_string, json_value, object_mut, remove_field, value_from_json,
    value_from_str,
};
use crate::config::{
    ChartConfig, ChartScreenshotSettingsConfig, DetachedChartWindowConfig, KeroseneConfig,
    MacroIndicatorsConfig,
};

mod annotations;
mod detached;
mod ema_clouds;
mod markers;
mod screenshot;

mod moving_averages;

#[test]
fn volatility_window_round_trips_and_legacy_comparisons_retain_their_wire_format() {
    let legacy: crate::config::SpaghettiChartConfig = value_from_json(
        serde_json::json!({"id": 9, "symbols": ["BTC"]}),
        "legacy comparison",
    );
    assert_eq!(legacy.volatility_window, None);
    assert!(
        json_value(&legacy, "comparison")
            .get("volatility_window")
            .is_none()
    );
    for window in crate::spaghetti::VolatilityWindow::ALL {
        let chart = crate::config::SpaghettiChartConfig {
            volatility_window: Some(window),
            ..legacy.clone()
        };
        let json = json_value(&chart, "volatility");
        assert_eq!(
            json["volatility_window"],
            window.label().to_ascii_lowercase()
        );
        let decoded: crate::config::SpaghettiChartConfig =
            value_from_json(json, "restore volatility");
        assert_eq!(decoded, chart);
    }
}
