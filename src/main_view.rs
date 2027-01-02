mod chart_highlight;
mod grid;
mod onboarding;
mod panes;
mod placement;
mod title_bar;
mod unlock;
mod windows;

pub(crate) use chart_highlight::{chart_highlight_frame, draw_chart_highlight};
pub(crate) use title_bar::{STATUS_TOGGLES_WIDTH, TIME_ZONE_PICKER_WIDTH};

use crate::app_state::TradingTerminal;
use crate::canvas_state::WorkspaceId;
use crate::message::Message;
use iced::widget::container as container_style;
use iced::widget::{column, container, stack};
use iced::{Element, Fill, Theme};

// ---------------------------------------------------------------------------
// Main window shell
// ---------------------------------------------------------------------------

impl TradingTerminal {
    pub(crate) fn view_main(&self) -> Element<'_, Message> {
        self.view_main_with_top_bar(self.view_account_summary_bar())
    }

    pub(crate) fn view_main_with_top_bar<'a>(
        &'a self,
        top_bar: Element<'a, Message>,
    ) -> Element<'a, Message> {
        let theme = self.theme();
        let transparent_window = self.window_transparency_enabled;

        let mut main_column = column![top_bar]
            .spacing(self.pane_border_thickness)
            .width(Fill)
            .height(Fill);
        if self.ticker_tape_enabled {
            main_column = main_column.push(self.view_ticker_tape_bar());
        }
        if let Some(placement_bar) = self.view_widget_placement_bar(WorkspaceId::Main, &theme) {
            main_column = main_column.push(placement_bar);
        }
        let main_content: Element<'_, Message> =
            main_column.push(self.view_main_pane_grid()).into();

        let mut layers: Vec<Element<'_, Message>> = vec![main_content];

        if let Some(toast_overlay) = self.view_toast_overlay(&theme) {
            layers.push(toast_overlay);
        }

        if self.last_focused_workspace == WorkspaceId::Main
            && let Some(alfred_overlay) = self.view_alfred_overlay(&theme)
        {
            layers.push(alfred_overlay);
        }

        if self.show_unlock_credentials_popup && self.encrypted_credentials_locked() {
            layers.push(self.view_unlock_credentials_popup());
        }

        if let Some(modal) = self.view_position_tpsl_modal(WorkspaceId::Main) {
            layers.push(modal);
        }

        let main_stack: Element<'_, Message> = stack(layers).width(Fill).height(Fill).into();

        container(
            column![main_stack, self.view_status_bar()]
                .spacing(self.pane_border_thickness)
                .width(Fill)
                .height(Fill),
        )
        .width(Fill)
        .height(Fill)
        .style(move |theme: &Theme| container_style::Style {
            background: (!transparent_window)
                .then(|| theme.extended_palette().background.base.color.into()),
            text_color: Some(theme.palette().text),
            ..Default::default()
        })
        .into()
    }
}
