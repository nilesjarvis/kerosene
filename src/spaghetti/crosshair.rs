use super::RenderContext;
use crate::chart::crosshair_style::{CrosshairStyleRender, draw_crosshair_style};
use iced::alignment;
use iced::widget::canvas;
use iced::{Color, Point};

// ---------------------------------------------------------------------------
// Comparison Chart Crosshair
// ---------------------------------------------------------------------------

pub(super) fn draw_crosshair_overlay(
    ctx: &RenderContext<'_>,
    value_label_at_y: impl Fn(f32) -> Option<String>,
) -> canvas::Geometry {
    let mut overlay = canvas::Frame::new(ctx.renderer, ctx.bounds.size());
    if let Some(pos) = ctx.cursor_in_plot() {
        draw_crosshair_style(
            &mut overlay,
            ctx.theme,
            CrosshairStyleRender {
                style: ctx.crosshair_style,
                guide_lines_enabled: ctx.crosshair_guides_enabled,
                crosshair_scale: ctx.crosshair_scale,
                position: pos,
                width: ctx.chart_w,
                height: ctx.chart_h,
                fisheye: crate::chart::fisheye::ChartFisheye::disabled(),
                accent_color: None,
                racing_hud_metrics: None,
            },
        );

        let text_color = if ctx.volatility {
            ctx.theme.palette().text
        } else {
            Color::WHITE
        };
        if let Some(content) = value_label_at_y(pos.y) {
            overlay.fill_text(canvas::Text {
                content,
                position: Point::new(ctx.chart_w + 4.0, pos.y),
                color: text_color,
                size: iced::Pixels(10.0),
                align_x: alignment::Horizontal::Left.into(),
                align_y: alignment::Vertical::Center,
                font: crate::app_fonts::monospace_font(),
                ..canvas::Text::default()
            });
        }

        let cursor_ts = ctx.left_ts + (pos.x as f64 / ctx.time_px_per_ms);
        let time_label = ctx.time_label(cursor_ts);
        overlay.fill_text(canvas::Text {
            content: time_label,
            position: Point::new(
                if ctx.volatility {
                    pos.x.max(24.0)
                } else {
                    pos.x
                },
                ctx.chart_h + 4.0,
            ),
            color: text_color,
            size: iced::Pixels(10.0),
            align_x: alignment::Horizontal::Center.into(),
            align_y: alignment::Vertical::Top,
            font: crate::app_fonts::monospace_font(),
            ..canvas::Text::default()
        });
    }

    overlay.into_geometry()
}
