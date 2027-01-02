mod components;
mod styles;

use super::chart_highlight::ChartHighlightSurface;
use crate::app_state::TradingTerminal;
use crate::canvas_state::WorkspaceId;
use crate::helpers::pane_title;
use crate::message::Message;
use crate::pane_state::PaneKind;
use components::{
    income_alerts_button, income_refresh_button, pane_close_button, pane_drag_ghost_body,
    pane_refresh_button, widget_placement_overlay,
};
use iced::widget::{container, pane_grid, row, stack, text};
use iced::{Element, Fill, Theme};
use styles::{
    PANE_BORDER_WIDTH, drag_ghost_title_color, pane_body_style, pane_content_style,
    pane_drag_ghost_style, pane_drag_ghost_title_bar_style, pane_grid_style, pane_title_bar_style,
    subtle_pane_title_color,
};

// ---------------------------------------------------------------------------
// Pane Chrome
// ---------------------------------------------------------------------------

impl TradingTerminal {
    pub(super) fn view_main_pane_grid(&self) -> Element<'_, Message> {
        self.view_workspace_pane_grid(WorkspaceId::Main)
    }

    pub(crate) fn view_workspace_pane_grid(&self, workspace: WorkspaceId) -> Element<'_, Message> {
        let Some(panes) = self.workspace_panes(workspace) else {
            return container(text("Canvas unavailable")).into();
        };
        let chart_count = self.charts.len();
        let pane_count = panes.iter().count();
        let pane_border_thickness = self.pane_border_thickness;
        let pane_dividers_enabled = self.pane_dividers_enabled;
        let pane_corner_radius = self.pane_corner_radius;
        let placing_widget = (self.add_widget_workspace == workspace)
            .then_some(self.placing_widget)
            .flatten();
        let placement_hover = self.widget_placement_hover;

        let pane_grid_widget = pane_grid(panes, |pane, kind, _is_maximized| {
            let title = pane_title(self, kind);

            if self.workspace_dragging_pane(workspace) == Some(pane) {
                let title_bar = pane_grid::TitleBar::new(
                    text(title)
                        .size(11)
                        .font(crate::app_fonts::monospace_font())
                        .style(|theme: &Theme| iced::widget::text::Style {
                            color: Some(drag_ghost_title_color(theme)),
                        }),
                )
                .padding([3, 6])
                .style(move |theme: &Theme| {
                    pane_drag_ghost_title_bar_style(theme, pane_corner_radius)
                });

                return pane_grid::Content::new(pane_drag_ghost_body())
                    .title_bar(title_bar)
                    .style(move |theme: &Theme| pane_drag_ghost_style(theme, pane_corner_radius));
            }

            let content = self.view_pane_content(workspace, pane, kind, chart_count);
            // iced paints container borders before children, so full-bleed
            // widget backgrounds would cover the pane outline below the title
            // bar. Inset the body by the border width and stroke the wrapper
            // itself so the side/bottom lines stay continuous with the
            // header's outline.
            let content: Element<'_, Message> = container(content)
                .width(Fill)
                .height(Fill)
                .padding(iced::Padding {
                    top: 0.0,
                    right: PANE_BORDER_WIDTH,
                    bottom: PANE_BORDER_WIDTH,
                    left: PANE_BORDER_WIDTH,
                })
                .style(move |theme: &Theme| {
                    pane_body_style(theme, pane_corner_radius, pane_dividers_enabled)
                })
                .into();
            let widget_padding = self.widget_padding_for_kind(kind);
            let content = if widget_padding > 0.0 {
                container(content)
                    .width(Fill)
                    .height(Fill)
                    .padding(widget_padding)
                    .into()
            } else {
                content
            };
            let content = if let Some(widget) = placing_widget {
                let hovered_placement = placement_hover.and_then(|(hovered_pane, placement)| {
                    (hovered_pane == pane).then_some(placement)
                });
                stack![
                    content,
                    widget_placement_overlay(workspace, pane, widget.label(), hovered_placement)
                ]
                .width(Fill)
                .height(Fill)
                .into()
            } else {
                content
            };
            let close_btn = pane_close_button(workspace, pane, pane_count, kind.can_be_closed());
            let controls_row = if let PaneKind::Chart(chart_id) = kind {
                let header_collapsed = self
                    .charts
                    .get(chart_id)
                    .is_some_and(|instance| instance.header_collapsed);
                row![
                    self.view_chart_header_collapse_button(*chart_id, header_collapsed),
                    self.view_chart_add_button(workspace, pane),
                    self.view_detach_chart_button(*chart_id),
                    close_btn
                ]
            } else if matches!(kind, PaneKind::Portfolio) {
                row![pane_refresh_button(), close_btn]
            } else if matches!(kind, PaneKind::Income) {
                row![
                    income_refresh_button(self.income.refresh.loading),
                    income_alerts_button(self.income_alerts_enabled),
                    close_btn
                ]
            } else if matches!(kind, PaneKind::TelegramFeed) {
                row![self.view_telegram_status_chip(), close_btn]
            } else if let PaneKind::XFeed(id) = kind {
                row![self.view_x_feed_status_chip(*id), close_btn]
            } else {
                row![close_btn]
            }
            .spacing(4)
            .align_y(iced::Alignment::Center);
            let controls = pane_grid::Controls::new(controls_row);

            let title_text = text(title)
                .size(11)
                .font(crate::app_fonts::monospace_font())
                .style(|theme: &Theme| iced::widget::text::Style {
                    color: Some(subtle_pane_title_color(theme)),
                });
            let title_bar = pane_grid::TitleBar::new(title_text);
            let title_bar = if placing_widget.is_some() {
                title_bar
            } else {
                title_bar.controls(controls).always_show_controls()
            };
            let title_bar = title_bar.padding([3, 6]).style(move |theme: &Theme| {
                pane_title_bar_style(theme, pane_corner_radius, pane_dividers_enabled)
            });

            pane_grid::Content::new(content)
                .title_bar(title_bar)
                .style(move |theme: &Theme| {
                    pane_content_style(theme, pane_corner_radius, pane_dividers_enabled)
                })
        })
        .width(Fill)
        .height(Fill)
        .spacing(pane_border_thickness)
        .min_size(self.pane_grid_min_size())
        .on_click(move |pane| {
            if placing_widget.is_some() {
                Message::NoOp
            } else {
                Message::PaneClicked(workspace, pane)
            }
        })
        .style(move |theme: &Theme| {
            pane_grid_style(
                theme,
                pane_corner_radius,
                pane_border_thickness,
                pane_dividers_enabled,
            )
        });
        let pane_grid_widget = if placing_widget.is_some() {
            pane_grid_widget
        } else {
            pane_grid_widget
                .on_resize(6, move |event| Message::PaneResized(workspace, event))
                .on_drag(move |event| Message::PaneDragged(workspace, event))
        };

        let grid = self.view_with_chart_highlights(
            pane_grid_widget.into(),
            ChartHighlightSurface::Grid {
                panes,
                dragging: self.workspace_dragging_pane(workspace),
            },
        );
        container(grid)
            .width(Fill)
            .height(Fill)
            .padding([0.0, self.outer_widget_border_padding()])
            .into()
    }
}
