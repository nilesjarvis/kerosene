use super::RenderContext;
use iced::alignment;
use iced::widget::canvas;
use iced::{Color, Point};

// ---------------------------------------------------------------------------
// Comparison Chart Axes
// ---------------------------------------------------------------------------

pub(super) fn draw_value_grid(
    frame: &mut canvas::Frame,
    ctx: &RenderContext<'_>,
    value_hi: f64,
    value_range: f64,
    show_grid: bool,
    format_value: impl Fn(f64) -> String,
) {
    let grid_steps = if ctx.volatility {
        (ctx.chart_h / 32.0).clamp(1.0, 6.0) as usize
    } else {
        6
    };
    for i in 0..=grid_steps {
        let frac = i as f32 / grid_steps as f32;
        let y = frac * ctx.chart_h;
        if show_grid {
            let line = canvas::Path::line(Point::new(0.0, y), Point::new(ctx.chart_w, y));
            frame.stroke(
                &line,
                canvas::Stroke::default()
                    .with_color(Color {
                        a: 0.06,
                        ..ctx.theme.palette().text
                    })
                    .with_width(1.0),
            );
        }
        let value = value_hi - (frac as f64) * value_range;
        let y = if ctx.volatility {
            let y = y.clamp(6.0, (ctx.chart_h - 6.0).max(6.0));
            if ctx
                .cursor_in_plot()
                .is_some_and(|pos| (pos.y - y).abs() < 13.0)
            {
                continue;
            }
            y
        } else {
            y
        };
        frame.fill_text(canvas::Text {
            content: format_value(value),
            position: Point::new(ctx.chart_w + 4.0, y),
            color: Color {
                a: 0.45,
                ..ctx.theme.palette().text
            },
            size: iced::Pixels(10.0),
            align_x: alignment::Horizontal::Left.into(),
            align_y: alignment::Vertical::Center,
            font: crate::app_fonts::monospace_font(),
            ..canvas::Text::default()
        });
    }
}

pub(super) fn draw_value_axis_border(frame: &mut canvas::Frame, ctx: &RenderContext<'_>) {
    let axis_border = canvas::Path::line(
        Point::new(ctx.chart_w, 0.0),
        Point::new(ctx.chart_w, ctx.chart_h),
    );
    frame.stroke(
        &axis_border,
        canvas::Stroke::default()
            .with_color(Color {
                a: 0.10,
                ..ctx.theme.palette().text
            })
            .with_width(1.0),
    );
}

pub(super) fn draw_time_axis(frame: &mut canvas::Frame, ctx: &RenderContext<'_>) {
    let label_count = if ctx.volatility {
        (ctx.chart_w / 65.0).clamp(2.0, 7.0) as usize + 1
    } else {
        7
    };
    for i in 0..label_count {
        let frac = i as f64 / (label_count - 1).max(1) as f64;
        let ts = ctx.left_ts + frac * ctx.visible_ms;
        let x = (frac * ctx.chart_w as f64) as f32;
        if ctx.volatility
            && ctx
                .cursor_in_plot()
                .is_some_and(|pos| (pos.x.max(24.0) - x).abs() < 48.0)
        {
            continue;
        }
        if x > 10.0 && x < ctx.chart_w - 10.0 {
            let label = ctx.time_label(ts);
            frame.fill_text(canvas::Text {
                content: label,
                position: Point::new(x, ctx.chart_h + 4.0),
                color: Color {
                    a: 0.45,
                    ..ctx.theme.palette().text
                },
                size: iced::Pixels(10.0),
                align_x: alignment::Horizontal::Center.into(),
                align_y: alignment::Vertical::Top,
                font: crate::app_fonts::monospace_font(),
                ..canvas::Text::default()
            });
        }
    }
}

pub(super) fn draw_session_start_line(
    frame: &mut canvas::Frame,
    ctx: &RenderContext<'_>,
    ts_to_x: &impl Fn(u64) -> f32,
    base_timestamp: Option<u64>,
) {
    if let Some(base_ts) = base_timestamp {
        let base_x = ts_to_x(base_ts);
        if base_x >= 0.0 && base_x <= ctx.chart_w {
            let dash_len: f32 = 4.0;
            let gap_len: f32 = 3.0;
            let mut y = 0.0_f32;
            while y < ctx.chart_h {
                let end = (y + dash_len).min(ctx.chart_h);
                let seg = canvas::Path::line(Point::new(base_x, y), Point::new(base_x, end));
                frame.stroke(
                    &seg,
                    canvas::Stroke::default()
                        .with_color(Color {
                            a: 0.2,
                            ..ctx.theme.palette().text
                        })
                        .with_width(1.0),
                );
                y += dash_len + gap_len;
            }
        }
    }
}
