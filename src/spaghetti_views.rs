mod chart_area;
mod controls;
mod editor;
mod style_menu;
mod toolbar;

use crate::app_state::TradingTerminal;
use crate::message::Message;
use crate::spaghetti_state::SpaghettiChartId;
use iced::widget::{column, container, pane_grid, rule, text};
use iced::{Color, Element, Fill, Theme};

const DETACHED_SPAGHETTI_WINDOW_TITLE: &str = "Kerosene Comparison Chart";

impl TradingTerminal {
    pub(crate) fn view_detached_spaghetti_window(
        &self,
        id: SpaghettiChartId,
    ) -> Element<'_, Message> {
        container(self.view_spaghetti_chart_body(id))
            .width(Fill)
            .height(Fill)
            .padding(4)
            .style(|theme: &Theme| container::Style {
                background: Some(theme.extended_palette().background.base.color.into()),
                text_color: Some(theme.palette().text),
                ..Default::default()
            })
            .into()
    }

    /// Title string for a detached spaghetti chart window.
    pub(crate) fn detached_spaghetti_window_title(&self, id: SpaghettiChartId) -> String {
        if let Some(inst) = self.spaghetti_charts.get(&id) {
            let mode = if inst.canvas.volatility.is_some() {
                "Volatility"
            } else if inst.pair_mode {
                "Pair Ratio Chart"
            } else {
                "Comparison Chart"
            };
            let symbols: Vec<&str> = inst
                .canvas
                .series
                .iter()
                .map(|s| s.display.as_str())
                .collect();
            if symbols.is_empty() {
                format!("Kerosene {mode}")
            } else {
                format!("Kerosene {mode} - {}", symbols.join(", "))
            }
        } else {
            DETACHED_SPAGHETTI_WINDOW_TITLE.to_string()
        }
    }

    /// Shared body for both docked and detached spaghetti charts.
    fn view_spaghetti_chart_body(&self, id: SpaghettiChartId) -> Element<'_, Message> {
        let theme = self.theme();
        let Some(inst) = self.spaghetti_charts.get(&id) else {
            return container(
                text("Chart not found")
                    .size(14)
                    .color(theme.palette().danger),
            )
            .width(Fill)
            .height(Fill)
            .center(Fill)
            .into();
        };

        // Editor overlay for adding/removing symbols
        if inst.editor_open {
            return self.view_spaghetti_editor(id, inst);
        }

        let toolbar = self.view_spaghetti_toolbar(id, inst);
        let tf_row = self.view_spaghetti_controls(id, inst);
        let chart_area = self.view_spaghetti_chart_area(inst, &theme);

        let padded_toolbar = container(toolbar).width(Fill).padding([0, 4]);
        let padded_chart_area = container(chart_area)
            .width(Fill)
            .height(Fill)
            .padding([0, 4]);
        let content = column![
            padded_toolbar,
            spaghetti_controls_separator(),
            tf_row,
            spaghetti_controls_separator(),
            padded_chart_area
        ]
        .spacing(0)
        .width(Fill)
        .height(Fill);

        let mut chart_layers: Vec<Element<'_, Message>> = vec![content.into()];
        if inst.style_menu_open {
            chart_layers.push(self.view_spaghetti_style_menu(id, inst));
        }

        container(iced::widget::stack(chart_layers))
            .width(Fill)
            .height(Fill)
            .padding([4, 0])
            .into()
    }

    pub(crate) fn view_spaghetti_chart(
        &self,
        id: SpaghettiChartId,
        _pane: pane_grid::Pane,
    ) -> Element<'_, Message> {
        self.view_spaghetti_chart_body(id)
    }
}

fn spaghetti_controls_separator() -> Element<'static, Message> {
    rule::horizontal(1)
        .style(|theme: &Theme| rule::Style {
            color: Color {
                a: 0.10,
                ..theme.extended_palette().background.weak.text
            },
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        })
        .into()
}
