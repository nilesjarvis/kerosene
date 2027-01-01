use super::CLIENT;
use crate::network_activity::HttpRequestExt as _;
use serde::Deserialize;

// MarketGrep (marketgrep.com), CC BY 4.0. The caret identifies the index.
pub(crate) const URL: &str = "https://www.marketgrep.com/api/intraday/%5EVIX";

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct VixQuote {
    pub value: f64,
    /// Only the explicit previous close has no intraday bar timestamp.
    pub bar_ms: Option<u64>,
    pub delay_seconds: u32,
    pub closed: bool,
}

#[derive(Deserialize)]
struct Intraday {
    ticker: String,
    bars: Vec<Bar>,
    meta: Metadata,
}

#[derive(Deserialize)]
struct Bar {
    ts: u64,
    close: Option<f64>,
}

#[derive(Deserialize)]
struct Metadata {
    market_state: String,
    delay_seconds: u32,
    previous_close: Option<f64>,
}

pub(crate) async fn fetch_vix() -> Result<VixQuote, String> {
    let response = CLIENT
        .get(URL)
        .query(&[("compact", "true")])
        .send_observed()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| format!("VIX request failed: {e}"))?;

    response
        .json::<Intraday>()
        .await
        .map_err(|e| format!("VIX response parse failed: {e}"))?
        .quote()
}

impl Intraday {
    fn quote(self) -> Result<VixQuote, String> {
        if self.ticker != "^VIX" {
            return Err("Unexpected VIX instrument".into());
        }

        // On holidays and before the first delayed bar, even a session marked
        // "regular" can have no bars. Never present the previous close as live.
        let (price, bar_ms) = match self.bars.iter().max_by_key(|bar| bar.ts) {
            Some(bar) => {
                let ms = bar
                    .ts
                    .checked_mul(1000)
                    .filter(|ms| *ms > 0)
                    .ok_or("Invalid VIX bar timestamp")?;
                (bar.close, Some(ms))
            }
            None => (self.meta.previous_close, None),
        };
        let value = price
            .filter(|value| value.is_finite() && *value > 0.0)
            .ok_or("Missing or invalid VIX level")?;
        Ok(VixQuote {
            value,
            bar_ms,
            delay_seconds: self.meta.delay_seconds,
            closed: self.meta.market_state == "closed",
        })
    }
}

#[cfg(test)]
mod tests;
