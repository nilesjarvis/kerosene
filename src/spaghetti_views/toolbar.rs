use crate::app_state::TradingTerminal;
use crate::message::Message;
use crate::spaghetti_state::{SpaghettiChartId, SpaghettiChartInstance};
use iced::widget::{button, row, svg, text, tooltip};
use iced::{Element, Length, Theme};

const TOOLBAR_ITEM_HEIGHT: f32 = 18.0;

const PLUS_ICON_SVG: &[u8] = br#"
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
     stroke="currentColor" stroke-width="2" stroke-linecap="round">
  <path d="M12 5v14"/>
  <path d="M5 12h14"/>
</svg>
"#;

const DETACH_ICON_SVG: &[u8] = br#"
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
     stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M15 3h6v6"/>
  <path d="M10 14 21 3"/>
  <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>
</svg>
"#;

impl TradingTerminal {
    pub(super) fn view_spaghetti_toolbar(
        &self,
        id: SpaghettiChartId,
        inst: &SpaghettiChartInstance,
    ) -> Element<'static, Message> {
        let theme = self.theme();
        let mut toolbar = row![].spacing(4).align_y(iced::Alignment::Center);

        for series in &inst.canvas.series {
            let sym = series.symbol.clone();
            let sid = id;
            let text_color = inst.canvas.series_render_color(&theme, series);
            let health = inst.health.get(&series.symbol);
            let status = health.map_or("", |health| {
                if health.stream_error.is_some() {
                    " · reconnecting"
                } else if health.error.is_some() {
                    " · retrying"
                } else if health.pending.is_some() {
                    " · loading"
                } else {
                    ""
                }
            });
            let status = if status.is_empty()
                && series.loaded
                && let Some(rv) = &inst.canvas.volatility
            {
                match rv
                    .history
                    .get(&series.symbol)
                    .and_then(|values| values.last())
                {
                    None => " · insufficient data",
                    Some((day, _))
                        if crate::spaghetti::Volatility::is_stale(*day, self.status_bar_now_ms) =>
                    {
                        " · stale"
                    }
                    _ => "",
                }
            } else {
                status
            };
            let remove_btn = button(
                text(format!("{}{status} x", series.display))
                    .size(10)
                    .color(text_color),
            )
            .on_press(Message::SpaghettiRemoveSymbol(sid, sym))
            .padding([1, 4])
            .height(Length::Fixed(TOOLBAR_ITEM_HEIGHT))
            .style(|theme: &Theme, _status| button::Style {
                background: Some(theme.extended_palette().background.weak.color.into()),
                border: iced::Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });
            let detail = health
                .and_then(|health| health.stream_error.clone().or_else(|| health.error.clone()))
                .unwrap_or_else(|| "Remove series".to_string());
            toolbar = toolbar.push(tooltip(
                remove_btn,
                text(detail).size(10),
                tooltip::Position::Bottom,
            ));
        }

        let plus_icon: Element<'static, Message> =
            svg(iced::widget::svg::Handle::from_memory(PLUS_ICON_SVG))
                .width(Length::Fixed(12.0))
                .height(Length::Fixed(12.0))
                .style(|theme: &Theme, _status| iced::widget::svg::Style {
                    color: Some(theme.palette().success),
                })
                .into();

        let edit_btn = button(plus_icon)
            .on_press(Message::SpaghettiOpenEditor(id))
            .padding([2, 5])
            .height(Length::Fixed(TOOLBAR_ITEM_HEIGHT))
            .style(|theme: &Theme, status| {
                let bg = match status {
                    button::Status::Hovered => theme.extended_palette().background.strong.color,
                    _ => theme.extended_palette().background.weak.color,
                };
                button::Style {
                    background: Some(bg.into()),
                    text_color: theme.palette().success,
                    border: iced::Border {
                        radius: 2.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            });

        toolbar = toolbar.push(edit_btn);

        let detach_icon: Element<'static, Message> =
            svg(iced::widget::svg::Handle::from_memory(DETACH_ICON_SVG))
                .width(Length::Fixed(12.0))
                .height(Length::Fixed(12.0))
                .style(|theme: &Theme, _status| iced::widget::svg::Style {
                    color: Some(theme.palette().text),
                })
                .into();

        let detach_btn = tooltip(
            button(detach_icon)
                .on_press(Message::OpenDetachedSpaghettiChart(id))
                .padding([2, 5])
                .height(Length::Fixed(TOOLBAR_ITEM_HEIGHT))
                .style(|theme: &Theme, status| {
                    let bg = match status {
                        button::Status::Hovered => theme.extended_palette().background.strong.color,
                        _ => theme.extended_palette().background.weak.color,
                    };
                    button::Style {
                        background: Some(bg.into()),
                        text_color: theme.palette().text,
                        border: iced::Border {
                            radius: 4.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                }),
            text(if inst.canvas.volatility.is_some() {
                "Open volatility chart in new window"
            } else {
                "Open comparison chart in new window"
            })
            .size(10)
            .font(crate::app_fonts::monospace_font()),
            tooltip::Position::Bottom,
        );

        let toolbar = toolbar.push(detach_btn);
        if inst.canvas.volatility.is_some() {
            toolbar.wrap().vertical_spacing(3).into()
        } else {
            toolbar.into()
        }
    }
}
