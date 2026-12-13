use crate::app_state::TradingTerminal;
use crate::message::Message;
use crate::spaghetti_state::SpaghettiChartInstance;
use iced::widget::{canvas, container, stack, text};
use iced::{Element, Fill, Theme};

impl TradingTerminal {
    pub(super) fn view_spaghetti_chart_area<'a>(
        &self,
        inst: &'a SpaghettiChartInstance,
        theme: &Theme,
    ) -> Element<'a, Message> {
        let chart_canvas = canvas(&inst.canvas).width(Fill).height(Fill);

        let empty_message = if inst.canvas.series.is_empty() {
            Some("Click + to add symbols to compare".to_string())
        } else if let Some(rv) = &inst.canvas.volatility
            && !rv.history.values().any(|points| !points.is_empty())
        {
            Some(
                if inst.health.values().any(|health| health.error.is_some()) {
                    "Daily history unavailable · retrying".to_string()
                } else if inst.canvas.series.iter().any(|s| !s.loaded) {
                    "Loading daily history…".to_string()
                } else {
                    format!("Need {} consecutive daily closes", rv.window.days() + 1)
                },
            )
        } else {
            None
        };

        if let Some(message) = empty_message {
            let placeholder = container(
                text(message)
                    .size(14)
                    .color(theme.extended_palette().background.weak.text),
            )
            .width(Fill)
            .height(Fill)
            .center(Fill);
            stack![chart_canvas, placeholder]
                .width(Fill)
                .height(Fill)
                .into()
        } else {
            stack![chart_canvas].width(Fill).height(Fill).into()
        }
    }
}
