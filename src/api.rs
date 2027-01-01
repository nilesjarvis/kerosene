mod calendar;
mod candles;
mod chart_asset_context;
mod exchange_stats;
mod exchange_symbols;
mod hype_etfs;
mod hype_unstaking_queue;
mod open_interest_caps;
mod order_book;
mod order_status;
mod outcome_volume;
pub(crate) mod proxy;
mod read_control;
mod sec;
mod shared_reads;
mod updates;
mod user_fills;
pub(crate) mod vix;
mod watchlist;

pub use calendar::{CalendarEvent, fetch_economic_calendar};
pub use candles::{
    Candle, candles_have_interior_gap, candles_have_interval_discontinuity,
    candles_have_missing_intervals, fetch_candles, is_valid_candle, normalize_candles,
    open_time_starts_after_gap, trailing_contiguous_run_start, trailing_exact_run_start,
};
pub(crate) use candles::{
    CandleFetchPolicy, ChartCandleFetchRequest, fetch_chart_backfill_candles,
};
pub(crate) use chart_asset_context::{fetch_chart_asset_context, fetch_spot_chart_asset_contexts};
pub(crate) use exchange_stats::{ExchangeStats, fetch_exchange_stats};
pub(crate) use exchange_symbols::fetch_listings_snapshot;
pub use exchange_symbols::{
    ExchangeSymbol, ExchangeSymbolsPayload, MarketType, OutcomeContract, OutcomeSymbolInfo,
    PerpDex, fetch_exchange_symbols, fetch_exchange_symbols_cached, spot_symbol_for_indexed_key,
};
pub(crate) use hype_etfs::fetch_hype_etfs;
pub(crate) use hype_unstaking_queue::fetch_hype_unstaking_queue;
pub(crate) use open_interest_caps::{fetch_open_interest_caps, fetch_perps_at_open_interest_cap};
pub use order_book::{BookLevel, OrderBook, fetch_order_book, parse_ws_book};
pub(crate) use order_status::{
    OrderStatusResult, fetch_order_status_by_cloid, fetch_order_status_by_oid,
};
pub(crate) use outcome_volume::{OutcomeVolume24h, fetch_outcome_volumes_24h};
pub(crate) use sec::{
    SecEarningsEvent, SecFilingSummary, SecFilingSummaryRequest, fetch_sec_earnings_events,
    fetch_sec_filing_summary, sec_filing_document_url,
};
#[cfg(test)]
pub(crate) use sec::{SecEarningsMetric, SecStructuredEarnings};
pub(crate) use updates::fetch_updates_snapshot;
pub use user_fills::{UserFill, UserFillsPage, UserFillsRequest, fetch_user_fills};
pub use watchlist::{
    WatchlistContext, WatchlistContextsResponse, fetch_screener_history, fetch_watchlist_contexts,
    fetch_watchlist_history,
};
pub(crate) use watchlist::{
    WatchlistEmaSample, fetch_watchlist_contexts_uncached, fetch_watchlist_ema,
};

use reqwest::{
    Client,
    header::{HeaderMap, HeaderValue, USER_AGENT},
};
use std::sync::LazyLock;

pub static CLIENT: LazyLock<Client> =
    LazyLock::new(|| client_builder().build().unwrap_or_else(|_| Client::new()));

fn client_builder() -> reqwest::ClientBuilder {
    let mut headers = HeaderMap::new();
    if let Ok(user_agent) = HeaderValue::from_str(KEROSENE_USER_AGENT) {
        headers.insert(USER_AGENT, user_agent);
    }
    Client::builder()
        .default_headers(headers)
        .timeout(std::time::Duration::from_secs(15))
        .connect_timeout(std::time::Duration::from_secs(5))
        .pool_idle_timeout(std::time::Duration::from_secs(60))
}

pub(crate) const KEROSENE_USER_AGENT: &str = concat!("Kerosene/", env!("CARGO_PKG_VERSION"));

pub const API_URL: &str = "https://api.hyperliquid.xyz/info";
pub const OUTCOME_ASSET_ID_OFFSET: u32 = 100_000_000;
pub const USDC_TOKEN_INDEX: u32 = 0;
pub const USDH_TOKEN_INDEX: u32 = 360;
