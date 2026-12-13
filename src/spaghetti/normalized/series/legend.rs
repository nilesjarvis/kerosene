use super::{RenderContext, series_render_color};
use crate::spaghetti::{ComparisonColorMode, Series};

use iced::alignment;
use iced::widget::canvas;
use iced::{Point, Size};

// ---------------------------------------------------------------------------
// Series Legend
// ---------------------------------------------------------------------------

pub(in crate::spaghetti::normalized) fn draw_legend(
    frame: &mut canvas::Frame,
    ctx: &RenderContext<'_>,
    color_mode: ComparisonColorMode,
    series_data: &[(&Series, Vec<(f32, f64)>)],
) {
    let mut legend_x = 8.0_f32;
    let mut legend_y = 8.0_f32;
    for (series, points) in series_data {
        let color = series_render_color(ctx.theme, color_mode, series);
        let content = if ctx.volatility {
            let reading = match ctx.cursor_in_plot() {
                Some(pos) => {
                    let half_day = ctx.day_width() * 0.5;
                    let i = points.partition_point(|(x, _)| *x <= pos.x - half_day);
                    points.get(i).filter(|(x, _)| *x <= pos.x + half_day)
                }
                None => points.last(),
            };
            match reading {
                Some((_, pct)) => format!("{} {pct:.2}%", series.display),
                None => format!("{} —", series.display),
            }
        } else {
            legend_label(&series.display, points)
        };
        // Reserve space for " 100.00%" so the other readings stay put on hover.
        let width = 22.0 + 6.0 * (series.display.chars().count() + 8) as f32;
        if ctx.volatility && legend_x > 8.0 && legend_x + width > ctx.chart_w {
            legend_x = 8.0;
            legend_y += 14.0;
        }
        frame.fill_rectangle(Point::new(legend_x, legend_y), Size::new(8.0, 8.0), color);
        frame.fill_text(canvas::Text {
            content,
            position: Point::new(legend_x + 12.0, legend_y + 4.0),
            color,
            size: iced::Pixels(10.0),
            align_x: alignment::Horizontal::Left.into(),
            align_y: alignment::Vertical::Center,
            font: crate::app_fonts::monospace_font(),
            ..canvas::Text::default()
        });
        if ctx.volatility {
            legend_x += width;
        } else {
            legend_y += 14.0;
        }
    }
}

pub(in crate::spaghetti::normalized) fn legend_label(
    display: &str,
    points: &[(f32, f64)],
) -> String {
    points
        .last()
        .map(|(_, pct)| format!("{display} {pct:+.2}%"))
        .unwrap_or_else(|| format!("{display} --"))
}
