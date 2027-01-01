mod components;
mod formatting;
#[cfg(test)]
mod tests;
mod track;

use crate::app_state::TradingTerminal;
use crate::message::Message;
use components::{
    ticker_tape_bar_style, ticker_tape_item, ticker_tape_section_separator, ticker_tape_separator,
    ticker_tape_stats,
};
use formatting::{TickerTapeItem, percent_change, vix_labels};
use iced::widget::{container, responsive, row, text};
use iced::{Element, Fill, Length, Theme};
use track::TickerTapeTrack;

// ---------------------------------------------------------------------------
// Ticker Tape
// ---------------------------------------------------------------------------

const TICKER_TAPE_HEIGHT: f32 = 34.0;
const TICKER_TAPE_ICON_SIZE: f32 = 16.0;
const TICKER_TAPE_ITEM_MIN_WIDTH: f32 = 148.0;
const TICKER_TAPE_ITEM_MAX_WIDTH: f32 = 240.0;
const TICKER_TAPE_ITEM_HORIZONTAL_PADDING: u16 = 12;
const TICKER_TAPE_ITEM_SPACING: u32 = 5;
const TICKER_TAPE_SEPARATOR_WIDTH: f32 = 1.0;
const TICKER_TAPE_SECTION_SEPARATOR_WIDTH: f32 = 1.0;
const TICKER_TAPE_STATS_WIDTH: f32 = 456.0;
const TICKER_TAPE_COMPACT_STATS_WIDTH: f32 = 356.0;
const TICKER_TAPE_TEXT_CHAR_WIDTH: f32 = 7.0;

fn ticker_tape_stats_width(available_width: f32) -> f32 {
    let width = (available_width - TICKER_TAPE_SECTION_SEPARATOR_WIDTH).max(0.0);
    if width < TICKER_TAPE_STATS_WIDTH + TICKER_TAPE_ITEM_MIN_WIDTH {
        width.min(TICKER_TAPE_COMPACT_STATS_WIDTH)
    } else {
        TICKER_TAPE_STATS_WIDTH
    }
}

impl TradingTerminal {
    pub(crate) fn ticker_tape_bar_height(&self) -> f32 {
        if self.ticker_tape_enabled {
            TICKER_TAPE_HEIGHT
        } else {
            0.0
        }
    }

    pub(crate) fn view_ticker_tape_bar(&self) -> Element<'_, Message> {
        container(
            responsive(|size| self.view_ticker_tape_bar_sized(size.width))
                .height(Length::Fixed(TICKER_TAPE_HEIGHT)),
        )
        .width(Fill)
        .height(Length::Fixed(TICKER_TAPE_HEIGHT))
        .padding([0.0, self.outer_widget_border_padding()])
        .into()
    }

    fn view_ticker_tape_bar_sized(&self, available_width: f32) -> Element<'_, Message> {
        let theme = self.theme();
        let items = self.ticker_tape_items();
        let denomination = self.display_denomination_context();
        let pane_corner_radius = self.pane_corner_radius;
        let dividers_enabled = self.pane_dividers_enabled;
        let stats_width = ticker_tape_stats_width(available_width);
        let tape_available_width =
            (available_width - stats_width - TICKER_TAPE_SECTION_SEPARATOR_WIDTH).max(0.0);

        let tape_layer: Element<'_, Message> = if items.is_empty() {
            container(
                text("No favourites")
                    .size(11)
                    .color(theme.extended_palette().background.weak.text),
            )
            .width(Fill)
            .height(Length::Fixed(TICKER_TAPE_HEIGHT))
            .padding([0, 12])
            .center_y(Length::Fixed(TICKER_TAPE_HEIGHT))
            .into()
        } else {
            let items: Vec<_> = items
                .into_iter()
                .map(|item| item.prepare(&denomination))
                .collect();
            let sequence_width: f32 = items
                .iter()
                .map(|item| item.width + TICKER_TAPE_SEPARATOR_WIDTH)
                .sum();
            let should_scroll = sequence_width > tape_available_width;
            let offset = if should_scroll {
                self.ticker_tape_scroll_px
                    .rem_euclid(f64::from(sequence_width)) as f32
            } else {
                0.0
            };
            let repetitions = if should_scroll { 2 } else { 1 };
            let mut segments = Vec::with_capacity(items.len() * repetitions);
            let repeated_items = if should_scroll {
                items.clone()
            } else {
                Vec::new()
            };
            for item in items.into_iter().chain(repeated_items) {
                let segment_width = item.width + TICKER_TAPE_SEPARATOR_WIDTH;
                let segment = row![
                    ticker_tape_item(item, &theme),
                    ticker_tape_separator(dividers_enabled),
                ]
                .spacing(0)
                .width(Length::Fixed(segment_width))
                .height(Length::Fixed(TICKER_TAPE_HEIGHT))
                .align_y(iced::Alignment::Center)
                .into();
                segments.push((segment, segment_width));
            }

            container(TickerTapeTrack::new(segments, offset))
                .width(Fill)
                .height(Length::Fixed(TICKER_TAPE_HEIGHT))
                .clip(true)
                .into()
        };

        let vix = vix_labels(
            &self.ticker_tape_vix,
            self.status_bar_now_ms,
            self.display_timezone,
        );

        container(
            row![
                tape_layer,
                ticker_tape_section_separator(dividers_enabled),
                ticker_tape_stats(self.ticker_tape_exchange_stats, vix, &theme, stats_width),
            ]
            .spacing(0)
            .width(Fill)
            .height(Length::Fixed(TICKER_TAPE_HEIGHT))
            .align_y(iced::Alignment::Center),
        )
        .width(Fill)
        .height(Length::Fixed(TICKER_TAPE_HEIGHT))
        .clip(true)
        .style(move |theme: &Theme| {
            ticker_tape_bar_style(theme, pane_corner_radius, dividers_enabled)
        })
        .into()
    }

    fn ticker_tape_items(&self) -> Vec<TickerTapeItem> {
        self.favourite_symbols
            .iter()
            .filter(|symbol| !self.symbol_key_is_hidden(symbol))
            .filter_map(|symbol| self.ticker_tape_item(symbol))
            .collect()
    }

    fn ticker_tape_item(&self, symbol: &str) -> Option<TickerTapeItem> {
        let symbol_meta = self.resolve_exchange_symbol_by_key_or_ticker(symbol);
        if symbol_meta.is_some_and(|symbol| !symbol.is_user_selectable_market()) {
            return None;
        }

        let ticker = match symbol_meta {
            Some(sym) => sym
                .outcome
                .as_ref()
                .map(|info| info.side_condition_short_label())
                .unwrap_or_else(|| Self::exchange_symbol_display_name(sym)),
            None => self.display_name_for_symbol(symbol),
        };
        let price = self.resolve_mid_for_symbol(symbol);
        let ctx = self
            .ticker_tape_ctxs
            .get(symbol)
            .or_else(|| symbol_meta.and_then(|symbol| self.ticker_tape_ctxs.get(&symbol.ticker)));
        let pct_24h = ctx.and_then(|ctx| percent_change(price, ctx.prev_day_px));

        Some(TickerTapeItem {
            symbol: symbol.to_string(),
            ticker,
            price,
            pct_24h,
        })
    }
}
