mod components;

use crate::app_state::TradingTerminal;
use crate::message::Message;
use crate::spaghetti;
use crate::spaghetti_state::{AnchorGranularityOption, SpaghettiChartId, SpaghettiChartInstance};
use crate::timeframe::TIMEFRAME_OPTIONS;
use components::{
    reload_button, reset_view_button, spaghetti_controls_button,
    spaghetti_controls_pick_list_style, spaghetti_controls_separator,
    spaghetti_controls_status_label, spaghetti_controls_strip, style_button,
};
use iced::widget::{container, pick_list, row, text, tooltip};
use iced::{Element, Length};

impl TradingTerminal {
    pub(super) fn view_spaghetti_controls(
        &self,
        id: SpaghettiChartId,
        inst: &SpaghettiChartInstance,
    ) -> Element<'static, Message> {
        if let Some(rv) = &inst.canvas.volatility {
            let mut controls = row![tooltip(
                container(text("Annualized RV").size(11)).padding([3, 8]),
                text("Realized volatility from completed daily closes · 365 days per year")
                    .size(11),
                tooltip::Position::Bottom
            )]
            .spacing(0)
            .align_y(iced::Alignment::Center);
            for window in spaghetti::VolatilityWindow::ALL {
                controls =
                    controls
                        .push(spaghetti_controls_separator())
                        .push(spaghetti_controls_button(
                            window.label(),
                            window == rv.window,
                            Message::VolatilityWindowChanged(id, window),
                        ));
            }
            return spaghetti_controls_strip(
                controls
                    .push(spaghetti_controls_separator())
                    .push(reload_button(id))
                    .push(spaghetti_controls_separator())
                    .push(reset_view_button(id))
                    .push(spaghetti_controls_separator())
                    .push(style_button(id, inst.style_menu_open)),
            );
        }
        let active_tf = inst.interval;
        let session_locked = inst.canvas.active_session.is_some();
        let mut tf_row = if session_locked {
            let mut r = row![].spacing(0).align_y(iced::Alignment::Center);

            let mut options = vec![AnchorGranularityOption::Auto];
            let now_ms = self.status_bar_now_ms;
            let session_span = inst
                .canvas
                .active_session
                .and_then(|session| session.start_ms(now_ms))
                .map(|start| now_ms.saturating_sub(start));
            for &tf in TIMEFRAME_OPTIONS {
                if session_span
                    .is_none_or(|span| Self::spaghetti_session_granularity_fits(span, tf))
                {
                    options.push(AnchorGranularityOption::Manual(tf));
                }
            }

            let selected = match inst.session_granularity {
                Some(tf) if options.contains(&AnchorGranularityOption::Manual(tf)) => {
                    AnchorGranularityOption::Manual(tf)
                }
                _ => AnchorGranularityOption::Auto,
            };

            let picker = pick_list(options, Some(selected), move |opt| match opt {
                AnchorGranularityOption::Auto => Message::SpaghettiSetSessionGranularityAuto(id),
                AnchorGranularityOption::Manual(tf) => Message::SpaghettiSwitchTimeframe(id, tf),
            })
            .width(Length::Shrink)
            .padding([3, 8])
            .text_size(11)
            .style(spaghetti_controls_pick_list_style);

            let reload_btn = reload_button(id);
            let reset_view_btn = reset_view_button(id);
            r = r
                .push(picker)
                .push(spaghetti_controls_separator())
                .push(reload_btn)
                .push(spaghetti_controls_separator())
                .push(reset_view_btn);

            if let Some(tf) = inst.session_granularity {
                r = r
                    .push(spaghetti_controls_separator())
                    .push(spaghetti_controls_status_label(format!(
                        "Anchor mode: manual {}",
                        tf.label()
                    )));
            }

            r
        } else {
            let picker = pick_list(TIMEFRAME_OPTIONS, Some(active_tf), move |tf| {
                Message::SpaghettiSwitchTimeframe(id, tf)
            })
            .width(Length::Shrink)
            .padding([3, 8])
            .text_size(11)
            .style(spaghetti_controls_pick_list_style);

            row![
                picker,
                spaghetti_controls_separator(),
                reload_button(id),
                spaghetti_controls_separator(),
                reset_view_button(id),
            ]
            .spacing(0)
            .align_y(iced::Alignment::Center)
        };

        if !inst.pair_mode {
            tf_row = tf_row
                .push(spaghetti_controls_separator())
                .push(style_button(id, inst.style_menu_open));

            let active_session = inst.canvas.active_session;

            for &session in spaghetti::SESSION_OPTIONS {
                if !session.is_available(self.status_bar_now_ms) {
                    continue;
                }
                let is_active = active_session == Some(session);
                tf_row =
                    tf_row
                        .push(spaghetti_controls_separator())
                        .push(spaghetti_controls_button(
                            session.label(),
                            is_active,
                            Message::SpaghettiSetSession(
                                id,
                                if is_active { None } else { Some(session) },
                            ),
                        ));
            }
        } else {
            tf_row = tf_row
                .push(spaghetti_controls_separator())
                .push(spaghetti_controls_button(
                    "LINE",
                    !inst.pair_candle_mode,
                    Message::PairSetCandleMode(id, false),
                ))
                .push(spaghetti_controls_separator())
                .push(spaghetti_controls_button(
                    "CANDLE",
                    inst.pair_candle_mode,
                    Message::PairSetCandleMode(id, true),
                ));

            let has_two = inst.canvas.series.len() >= 2;
            let pair_label = if has_two {
                format!(
                    "{} / {}",
                    inst.canvas.series[0].display, inst.canvas.series[1].display
                )
            } else {
                "Add two symbols".to_string()
            };
            tf_row = tf_row
                .push(spaghetti_controls_separator())
                .push(spaghetti_controls_status_label(pair_label));
        }

        spaghetti_controls_strip(tf_row)
    }
}
