pub(crate) mod book_inspector;
mod dom_ladder;
pub(crate) mod listings;
mod live_watchlist;
pub(crate) mod updates;
pub(crate) use live_watchlist::ema::{LiveWatchlistEmaKey, LiveWatchlistEmaState};
mod mids;
mod symbol_search;
mod types;

pub(crate) const MARKET_ASSET_CONTEXT_MAX_AGE_MS: u64 = 15_000;

#[derive(Default)]
pub(crate) struct TickerTapeVix {
    pub quote: Option<crate::api::vix::VixQuote>,
    pub request_id: u64,
    pub loading: bool,
    pub failed: bool,
}

pub use dom_ladder::DomLadderRow;
#[cfg(test)]
pub(crate) use dom_ladder::build_dom_ladder_rows;
#[cfg(test)]
pub(crate) use types::{
    DEFAULT_ORDER_BOOK_SPREAD_CHART_HEIGHT, MAX_ORDER_BOOK_SPREAD_CHART_HEIGHT,
    MIN_ORDER_BOOK_SPREAD_CHART_HEIGHT,
};
pub use types::{
    LiveWatchlistId, LiveWatchlistInstance, OrderBookDisplayMode, OrderBookId, OrderBookInstance,
    OrderBookSymbolMode,
};
pub(crate) use types::{
    LiveWatchlistRowData, SYMBOL_SEARCH_ALL_HIP3_DEXES, SymbolSearchMarketFilter,
    SymbolSearchSortMode, clamp_order_book_spread_chart_height,
};
