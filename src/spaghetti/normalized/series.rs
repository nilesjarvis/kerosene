use super::RenderContext;
use crate::spaghetti::{ComparisonColorMode, Series};

use iced::widget::canvas;
use iced::{Color, Point, Theme};

mod labels;
mod legend;

pub(super) use labels::draw_series_labels;
pub(super) use legend::draw_legend;

#[cfg(test)]
pub(super) use labels::{SeriesLabelAnchor, performance_label, stack_series_label_positions};
#[cfg(test)]
pub(super) use legend::legend_label;

// ---------------------------------------------------------------------------
// Normalized Series
// ---------------------------------------------------------------------------

pub(super) fn draw_series_lines(
    frame: &mut canvas::Frame,
    ctx: &RenderContext<'_>,
    series_data: &[(&Series, Vec<(f32, f64)>)],
    pct_to_y: &impl Fn(f64) -> f32,
    color_mode: ComparisonColorMode,
) {
    for (series, points) in series_data {
        let color = series_render_color(ctx.theme, color_mode, series);
        // Missing closes break the rolling window. Never join across that gap.
        for run in points.chunk_by(|a, b| !ctx.volatility || b.0 - a.0 <= ctx.day_width() * 1.5) {
            if let [(x, pct)] = run {
                if ctx.volatility {
                    frame.fill(
                        &canvas::Path::circle(Point::new(*x, pct_to_y(*pct)), 2.5),
                        color,
                    );
                }
                continue;
            }
            let mut path = canvas::path::Builder::new();
            for (idx, (x, pct)) in run.iter().enumerate() {
                let px = x.clamp(-10.0, ctx.chart_w + 10.0);
                let py = pct_to_y(*pct).clamp(-50.0, ctx.chart_h + 50.0);
                if idx == 0 {
                    path.move_to(Point::new(px, py));
                } else {
                    path.line_to(Point::new(px, py));
                }
            }
            frame.stroke(
                &path.build(),
                canvas::Stroke::default().with_color(color).with_width(1.5),
            );
        }
    }
}

fn series_render_color(theme: &Theme, color_mode: ComparisonColorMode, series: &Series) -> Color {
    match color_mode {
        ComparisonColorMode::Multi => series.color,
        ComparisonColorMode::Single => crate::spaghetti::SpaghettiCanvas::single_color(theme),
    }
}

#[cfg(test)]
mod tests;
