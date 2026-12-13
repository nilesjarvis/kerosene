use super::Series;
use crate::api::Candle;
use iced::{Color, Theme};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[cfg(test)]
mod tests;

pub(super) const DAY_MS: u64 = 86_400_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VolatilityWindow {
    #[serde(rename = "7d")]
    Days7,
    #[serde(rename = "30d")]
    Days30,
    #[serde(rename = "90d")]
    Days90,
}

impl VolatilityWindow {
    pub(crate) const ALL: [Self; 3] = [Self::Days7, Self::Days30, Self::Days90];

    pub(crate) fn days(self) -> usize {
        match self {
            Self::Days7 => 7,
            Self::Days30 => 30,
            Self::Days90 => 90,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Days7 => "7D",
            Self::Days30 => "30D",
            Self::Days90 => "90D",
        }
    }
}

/// The default theme shares its primary and success accent. Fill in distinct
/// colors from a built-in palette with enough contrast for the background.
pub(super) fn line_colors(theme: &Theme) -> Vec<Color> {
    let p = theme.palette();
    let fallback = if theme.extended_palette().is_dark {
        Theme::TokyoNight
    } else {
        Theme::Light
    };
    let extra = fallback.palette();
    let mut colors = Vec::new();
    for color in [
        p.success,
        p.danger,
        p.primary,
        extra.primary,
        extra.success,
        extra.danger,
        p.warning,
    ] {
        if !colors.contains(&color) {
            colors.push(color);
        }
    }
    colors
}

/// Each series keeps its source candles for local window changes. Only these
/// precomputed, annualized percentages reach the line renderer.
#[derive(Clone)]
pub(crate) struct Volatility {
    pub(crate) window: VolatilityWindow,
    pub(crate) history: HashMap<String, Vec<(u64, f64)>>,
}

impl Volatility {
    pub(crate) fn new(window: VolatilityWindow) -> Self {
        Self {
            window,
            history: HashMap::new(),
        }
    }

    pub(crate) fn set_window(&mut self, window: VolatilityWindow, series: &[Series]) {
        self.window = window;
        for s in series {
            self.update(s);
        }
    }

    pub(crate) fn update(&mut self, series: &Series) {
        self.history.insert(
            series.symbol.clone(),
            realized_volatility(&series.candles, self.window),
        );
    }

    pub(crate) fn is_stale(day: u64, now_ms: u64) -> bool {
        Self::refresh_due(day.saturating_add(DAY_MS), now_ms)
    }

    pub(crate) fn refresh_due(last_request_ms: u64, now_ms: u64) -> bool {
        // Allow the provider a few seconds to finalize the previous day.
        now_ms.saturating_sub(10_000) / DAY_MS > last_request_ms / DAY_MS
    }
}

/// Sum squared log returns over N consecutive UTC days. A missing or invalid
/// close breaks the run until N fresh returns are available again.
fn realized_volatility(candles: &[Candle], window: VolatilityWindow) -> Vec<(u64, f64)> {
    let days = window.days();
    let mut values = Vec::with_capacity(candles.len().saturating_sub(days));
    let mut squared = vec![0.0; days];
    let mut consecutive = 0;
    for (a, b) in candles.iter().zip(candles.iter().skip(1)) {
        if a.open_time.checked_add(DAY_MS) != Some(b.open_time)
            || ![a, b]
                .iter()
                .all(|c| c.close.is_finite() && c.close > 0.0 && c.volume > 0.0)
        {
            consecutive = 0;
            continue;
        }
        squared[consecutive % days] = (b.close.ln() - a.close.ln()).powi(2);
        consecutive += 1;
        if consecutive >= days {
            let sum: f64 = squared.iter().sum();
            values.push((b.open_time, 100.0 * (365.0 * sum / days as f64).sqrt()));
        }
    }
    values
}
