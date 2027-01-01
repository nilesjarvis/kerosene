use crate::api::ExchangeStats;
use crate::helpers;
use crate::message::Message;

use super::formatting::{PreparedTickerTapeItem, VixLabels, exchange_stat_usd_label, pct_color};
use super::{
    TICKER_TAPE_HEIGHT, TICKER_TAPE_ICON_SIZE, TICKER_TAPE_ITEM_HORIZONTAL_PADDING,
    TICKER_TAPE_ITEM_SPACING, TICKER_TAPE_SECTION_SEPARATOR_WIDTH, TICKER_TAPE_SEPARATOR_WIDTH,
    TICKER_TAPE_STATS_WIDTH,
};
use iced::widget::container as container_style;
use iced::widget::{button, container, row, rule, space, text, tooltip};
use iced::{Color, Element, Fill, Length, Theme};

// ---------------------------------------------------------------------------
// Ticker Tape Components
// ---------------------------------------------------------------------------

pub(super) fn ticker_tape_item(
    item: PreparedTickerTapeItem,
    theme: &Theme,
) -> Element<'static, Message> {
    let icon = helpers::symbol_icon(
        &item.symbol,
        TICKER_TAPE_ICON_SIZE as u16,
        theme.palette().text,
    )
    .map(Element::from)
    .unwrap_or_else(|| fallback_ticker_logo(&item.ticker, theme));
    let pct_color = pct_color(item.pct_24h, theme);
    let symbol = item.symbol;

    let content = row![
        icon,
        text(item.ticker)
            .size(12)
            .font(crate::app_fonts::monospace_font()),
        text(item.price_label)
            .size(12)
            .font(crate::app_fonts::monospace_font()),
        text(item.percent_label)
            .size(12)
            .font(crate::app_fonts::monospace_font())
            .color(pct_color),
    ]
    .spacing(TICKER_TAPE_ITEM_SPACING)
    .align_y(iced::Alignment::Center);

    let centered_content = container(content)
        .width(Fill)
        .height(Length::Fixed(TICKER_TAPE_HEIGHT))
        .center_y(Length::Fixed(TICKER_TAPE_HEIGHT));

    container(
        button(centered_content)
            .on_press(Message::SymbolSelected(symbol))
            .width(Fill)
            .height(Length::Fixed(TICKER_TAPE_HEIGHT))
            .padding([0, TICKER_TAPE_ITEM_HORIZONTAL_PADDING])
            .style(|theme: &Theme, status| ticker_tape_item_button_style(theme, status)),
    )
    .width(Length::Fixed(item.width))
    .center_y(Length::Fixed(TICKER_TAPE_HEIGHT))
    .clip(true)
    .into()
}

pub(super) fn ticker_tape_separator(dividers_enabled: bool) -> Element<'static, Message> {
    view_separator(dividers_enabled, TICKER_TAPE_SEPARATOR_WIDTH, 18.0, 0.10)
}

pub(super) fn ticker_tape_section_separator(dividers_enabled: bool) -> Element<'static, Message> {
    view_separator(
        dividers_enabled,
        TICKER_TAPE_SECTION_SEPARATOR_WIDTH,
        22.0,
        0.28,
    )
}

fn view_separator(
    dividers_enabled: bool,
    width: f32,
    height: f32,
    opacity: f32,
) -> Element<'static, Message> {
    container(
        rule::vertical(1).style(move |theme: &Theme| {
            ticker_tape_divider_style(theme, opacity, dividers_enabled)
        }),
    )
    .width(Length::Fixed(width))
    .height(height)
    .center_y(Length::Fixed(TICKER_TAPE_HEIGHT))
    .into()
}

pub(super) fn ticker_tape_divider_style(
    theme: &Theme,
    opacity: f32,
    dividers_enabled: bool,
) -> rule::Style {
    rule::Style {
        color: if dividers_enabled {
            Color {
                a: opacity,
                ..theme.extended_palette().background.weak.text
            }
        } else {
            Color::TRANSPARENT
        },
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

pub(super) fn ticker_tape_stats(
    stats: Option<ExchangeStats>,
    vix: VixLabels,
    theme: &Theme,
    width: f32,
) -> Element<'static, Message> {
    let compact = width < TICKER_TAPE_STATS_WIDTH;
    let volume = exchange_stat_usd_label(stats.map(|s| s.volume_24h_notional_usd));
    let interest = exchange_stat_usd_label(stats.map(|s| s.open_interest_notional_usd));
    let vix_stat = row![
        ticker_tape_stat("VIX", vix.value, theme),
        text(vix.status)
            .size(10)
            .color(theme.extended_palette().background.weak.text),
    ]
    .spacing(5)
    .align_y(iced::Alignment::Center);
    let content = row![
        ticker_tape_stat(
            if compact { "24h Vol" } else { "24h Volume" },
            volume,
            theme
        ),
        space::horizontal(),
        ticker_tape_stat(
            if compact { "OI" } else { "Open Interest" },
            interest,
            theme
        ),
        space::horizontal(),
        tooltip(
            vix_stat,
            text(vix.tooltip).size(11),
            tooltip::Position::Bottom
        )
        .style(container::rounded_box),
    ]
    .spacing(4)
    .align_y(iced::Alignment::Center);

    container(content)
        .width(Length::Fixed(width))
        .height(Length::Fixed(TICKER_TAPE_HEIGHT))
        .padding([0, if compact { 8 } else { 12 }])
        .center_y(Length::Fixed(TICKER_TAPE_HEIGHT))
        .clip(true)
        .into()
}

fn ticker_tape_stat(
    label: &'static str,
    value: String,
    theme: &Theme,
) -> Element<'static, Message> {
    row![
        text(label)
            .size(11)
            .color(theme.extended_palette().background.weak.text),
        text(value)
            .size(12)
            .font(crate::app_fonts::monospace_font()),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

pub(super) fn ticker_tape_bar_style(
    theme: &Theme,
    corner_radius: f32,
    dividers_enabled: bool,
) -> container_style::Style {
    let mut border_color = theme.extended_palette().background.strong.text;
    border_color.a = 0.10;

    container_style::Style {
        background: Some(theme.extended_palette().background.strong.color.into()),
        text_color: Some(theme.palette().text),
        border: iced::Border {
            width: 1.0,
            color: if dividers_enabled {
                border_color
            } else {
                Color::TRANSPARENT
            },
            radius: corner_radius.into(),
        },
        ..Default::default()
    }
}

fn fallback_ticker_logo(ticker: &str, theme: &Theme) -> Element<'static, Message> {
    let label = ticker
        .chars()
        .find(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string());
    let color = theme.palette().primary;

    container(
        text(label)
            .size(9)
            .font(crate::app_fonts::monospace_font())
            .color(color)
            .center(),
    )
    .center_x(Length::Fixed(TICKER_TAPE_ICON_SIZE))
    .center_y(Length::Fixed(TICKER_TAPE_ICON_SIZE))
    .style(move |_theme: &Theme| {
        let mut background = color;
        background.a = 0.12;

        container_style::Style {
            background: Some(background.into()),
            border: iced::Border {
                radius: (TICKER_TAPE_ICON_SIZE * 0.5).into(),
                width: 1.0,
                color,
            },
            ..Default::default()
        }
    })
    .into()
}

fn ticker_tape_item_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => {
            Some(theme.extended_palette().background.weak.color.into())
        }
        _ => None,
    };

    button::Style {
        background,
        text_color: theme.palette().text,
        border: iced::Border {
            radius: 3.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    }
}
