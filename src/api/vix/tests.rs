use super::*;
use serde_json::{Value, json};

fn sample(bars: Value) -> Value {
    json!({
        "ticker": "^VIX",
        "bars": bars,
        "meta": {
            "market_state": "regular", "delay_seconds": 900,
            "previous_close": 18.21, "last_price": null
        }
    })
}

fn parse(data: Value) -> Result<VixQuote, String> {
    serde_json::from_value::<Intraday>(data)
        .map_err(|e| e.to_string())?
        .quote()
}

#[test]
fn vix_uses_latest_index_bar_and_preserves_provider_delay() {
    let mut response = sample(json!([
        {"ts": 1798750800, "close": 19.23, "volume": 0},
        {"ts": 1798750500, "close": 19.37}
    ]));
    response["meta"]["market_state"] = json!("closed");
    let quote = parse(response).expect("index quote");
    assert_eq!(quote.value, 19.23);
    assert_eq!(quote.bar_ms, Some(1_798_750_800_000));
    assert_eq!(quote.delay_seconds, 900);
    assert!(quote.closed);
}

#[test]
fn vix_distinguishes_previous_close_when_there_are_no_bars() {
    let quote = parse(sample(json!([]))).expect("previous close");
    assert_eq!(quote.value, 18.21);
    assert_eq!(quote.bar_ms, None);
}

#[test]
fn vix_rejects_other_instruments_missing_prices_and_invalid_bars() {
    let mut response = sample(json!([]));
    response["ticker"] = json!("VIXY");
    assert!(parse(response).is_err());
    let mut response = sample(json!([]));
    response["meta"]["previous_close"] = Value::Null;
    assert!(parse(response).is_err());
    for close in [Value::Null, json!(0), json!(-1), json!("NaN")] {
        assert!(parse(sample(json!([{"ts": 1798750800, "close": close}]))).is_err());
    }
    assert!(parse(sample(json!([{"ts": 0, "close": 12.2}]))).is_err());
}
