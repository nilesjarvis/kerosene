mod axes;
mod crosshair;
mod helpers;
mod interaction;
mod model;
mod normalized;
mod ratio;
mod session;
mod state;
#[cfg(test)]
mod tests;
mod volatility;

use crate::chart_background::{draw_dotted_background, draw_gradient_background};
use crate::message::Message;
use iced::mouse;
use iced::widget::canvas;
use iced::{Color, Point, Rectangle, Renderer, Theme};

use self::helpers::{chart_time_window, global_time_range};
pub use self::model::ComparisonColorMode;
pub use self::model::{Series, SpaghettiCanvas, series_colors};
use self::state::SpaghettiChartState;
pub use session::{SESSION_OPTIONS, Session};
pub(crate) use volatility::Volatility;
pub use volatility::VolatilityWindow;

// ---------------------------------------------------------------------------
// Spaghetti (Comparison) Chart — Canvas-based
// ---------------------------------------------------------------------------

/// Right-side gutter reserved for the price axis and the series-label pills.
/// Wide enough to hold a logo plus a ~6-character ticker without truncation
/// (the label inset its text past the logo, eating into this budget).
const PRICE_AXIS_WIDTH: f32 = 72.0;
const TIME_AXIS_HEIGHT: f32 = 24.0;
const PRICE_PADDING_PCT: f64 = 0.08;

const ZOOM_SPEED: f32 = 1.12;

struct RenderContext<'a> {
    state: &'a SpaghettiChartState,
    renderer: &'a Renderer,
    theme: &'a Theme,
    bounds: Rectangle,
    chart_w: f32,
    chart_h: f32,
    left_ts: f64,
    right_ts: f64,
    visible_ms: f64,
    time_px_per_ms: f64,
    effective_max: u64,
    volatility: bool,
    crosshair_style: crate::config::ChartCrosshairStyle,
    crosshair_guides_enabled: bool,
    crosshair_scale: f32,
}

impl RenderContext<'_> {
    fn day_width(&self) -> f32 {
        (self.time_px_per_ms * volatility::DAY_MS as f64) as f32
    }

    fn cursor_in_plot(&self) -> Option<Point> {
        self.state
            .cursor_position
            .filter(|pos| pos.x < self.chart_w && pos.y < self.chart_h)
    }

    fn time_label(&self, ts: f64) -> String {
        if self.volatility {
            let day = volatility::DAY_MS as f64;
            let rounded = ((ts / day).round() * day) as i64;
            if let Some(date) = chrono::DateTime::from_timestamp_millis(rounded) {
                return date.format("%d %b").to_string();
            }
        }
        helpers::format_relative_time(self.effective_max as f64 - ts)
    }
}

impl SpaghettiCanvas {
    fn time_range(&self, loaded: &[&Series]) -> Option<(u64, u64)> {
        let Some(rv) = &self.volatility else {
            return global_time_range(loaded);
        };
        loaded
            .iter()
            .filter_map(|series| {
                let values = rv.history.get(&series.symbol)?;
                Some((values.first()?.0, values.last()?.0))
            })
            .reduce(|(start, end), (a, b)| (start.min(a), end.max(b)))
    }

    fn background_frame(&self, ctx: &RenderContext<'_>) -> canvas::Frame {
        let mut frame = canvas::Frame::new(ctx.renderer, ctx.bounds.size());
        frame.fill_rectangle(Point::ORIGIN, ctx.bounds.size(), Color::TRANSPARENT);

        if self.gradient_background {
            draw_gradient_background(
                &mut frame,
                ctx.theme,
                ctx.chart_w,
                ctx.chart_h,
                self.gradient_contrast,
            );
        }
        if self.dotted_background {
            draw_dotted_background(
                &mut frame,
                ctx.theme,
                ctx.chart_w,
                ctx.chart_h,
                self.dotted_background_opacity,
                crate::chart::fisheye::ChartFisheye::disabled(),
            );
        }
        frame
    }
}

// ---------------------------------------------------------------------------
// canvas::Program implementation
// ---------------------------------------------------------------------------

impl canvas::Program<Message> for SpaghettiCanvas {
    type State = SpaghettiChartState;

    fn update(
        &self,
        state: &mut SpaghettiChartState,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        self.update_interaction(state, event, bounds, cursor)
    }

    fn draw(
        &self,
        state: &SpaghettiChartState,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let loaded_series = self.loaded_series();
        if loaded_series.is_empty() {
            return vec![];
        }

        let chart_w = bounds.width - PRICE_AXIS_WIDTH;
        let chart_h = bounds.height - TIME_AXIS_HEIGHT;
        if chart_w <= 0.0 || chart_h <= 0.0 {
            return vec![];
        }

        let Some((global_min_ts, global_max_ts)) = self.time_range(&loaded_series) else {
            return vec![];
        };

        let effective_max = if global_min_ts == global_max_ts {
            global_max_ts + 3_600_000
        } else {
            global_max_ts
        };

        // A newly opened canvas may draw before its first interaction event.
        let px_per_ms = if self.volatility.is_some() && state.reset_epoch_seen != self.reset_epoch {
            self.reset_px_per_ms(chart_w, &loaded_series)
        } else {
            state.px_per_ms
        };
        let (left_ts, right_ts, visible_ms, time_px_per_ms) = chart_time_window(
            effective_max,
            self.base_timestamp,
            self.active_session,
            state.scroll_offset_ms,
            px_per_ms,
            chart_w,
        );

        let ctx = RenderContext {
            state,
            renderer,
            theme,
            bounds,
            chart_w,
            chart_h,
            left_ts,
            right_ts,
            visible_ms,
            time_px_per_ms,
            effective_max,
            volatility: self.volatility.is_some(),
            crosshair_style: self.crosshair_style,
            crosshair_guides_enabled: self.crosshair_guides_enabled,
            crosshair_scale: self.crosshair_scale,
        };
        if self.pair_ratio_mode && loaded_series.len() >= 2 {
            self.draw_pair_ratio(ctx, &loaded_series)
        } else {
            self.draw_percentages(
                ctx,
                &loaded_series,
                self.base_timestamp.unwrap_or(global_min_ts),
            )
        }
    }

    fn mouse_interaction(
        &self,
        state: &SpaghettiChartState,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        self.mouse_interaction_for(state, bounds, cursor)
    }
}
