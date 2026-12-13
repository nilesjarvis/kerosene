use crate::app_state::TradingTerminal;
use crate::timeframe::Timeframe;

use crate::spaghetti;

const SPAGHETTI_MAX_SESSION_CANDLES: u64 = 10_000;

pub(crate) type SpaghettiChartId = u64;

// ---------------------------------------------------------------------------
// Detached Spaghetti Window State
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(crate) struct DetachedSpaghettiWindowState {
    pub(crate) chart_id: SpaghettiChartId,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) x: Option<f32>,
    pub(crate) y: Option<f32>,
}

impl DetachedSpaghettiWindowState {
    pub(crate) fn new(chart_id: SpaghettiChartId) -> Self {
        Self {
            chart_id,
            width: crate::config::default_detached_chart_window_width(),
            height: crate::config::default_detached_chart_window_height(),
            x: None,
            y: None,
        }
    }

    pub(crate) fn from_config(config: &crate::config::DetachedSpaghettiWindowConfig) -> Self {
        Self {
            chart_id: config.chart_id,
            width: normalize_detached_spaghetti_dimension(
                config.width,
                crate::config::default_detached_chart_window_width(),
            ),
            height: normalize_detached_spaghetti_dimension(
                config.height,
                crate::config::default_detached_chart_window_height(),
            ),
            x: config.x.and_then(finite_f32_value),
            y: config.y.and_then(finite_f32_value),
        }
    }

    pub(crate) fn to_config(&self) -> crate::config::DetachedSpaghettiWindowConfig {
        crate::config::DetachedSpaghettiWindowConfig {
            chart_id: self.chart_id,
            width: normalize_detached_spaghetti_dimension(
                self.width,
                crate::config::default_detached_chart_window_width(),
            ),
            height: normalize_detached_spaghetti_dimension(
                self.height,
                crate::config::default_detached_chart_window_height(),
            ),
            x: self.x.and_then(finite_f32_value),
            y: self.y.and_then(finite_f32_value),
        }
    }

    pub(crate) fn size(&self) -> iced::Size {
        iced::Size::new(
            normalize_detached_spaghetti_dimension(
                self.width,
                crate::config::default_detached_chart_window_width(),
            ),
            normalize_detached_spaghetti_dimension(
                self.height,
                crate::config::default_detached_chart_window_height(),
            ),
        )
    }

    pub(crate) fn position(&self) -> iced::window::Position {
        self.x
            .zip(self.y)
            .and_then(|(x, y)| finite_spaghetti_window_point(x, y))
            .map(crate::window_chrome::restored_position)
            .unwrap_or(iced::window::Position::Centered)
    }
}

fn normalize_detached_spaghetti_dimension(value: f32, fallback: f32) -> f32 {
    finite_f32_value(value).map_or(fallback, |value| value.max(320.0))
}

fn finite_spaghetti_window_point(x: f32, y: f32) -> Option<iced::Point> {
    Some(iced::Point::new(finite_f32_value(x)?, finite_f32_value(y)?))
}

fn finite_f32_value(value: f32) -> Option<f32> {
    value.is_finite().then_some(value)
}

#[derive(Default, Clone)]
pub(crate) struct SpaghettiSeriesHealth {
    pub(crate) pending: Option<SpaghettiCandleFetch>,
    pub(crate) ws_during_fetch: Vec<crate::api::Candle>,
    pub(crate) last_ws_ms: Option<u64>,
    pub(crate) verified_ms: Option<u64>,
    pub(crate) full_refresh_required: bool,
    pub(crate) next_retry_ms: u64,
    pub(crate) stream_error: Option<String>,
    pub(crate) error: Option<String>,
    pub(crate) failures: u32,
}

pub(crate) struct SpaghettiChartInstance {
    pub(crate) health: std::collections::HashMap<String, SpaghettiSeriesHealth>,
    pub(crate) id: SpaghettiChartId,
    pub(crate) watchlist_preset_id: Option<crate::config::WatchlistPresetId>,
    pub(crate) canvas: spaghetti::SpaghettiCanvas,
    pub(crate) interval: Timeframe,
    pub(crate) pair_mode: bool,
    pub(crate) pair_candle_mode: bool,
    pub(crate) session_granularity: Option<Timeframe>,
    pub(crate) style_menu_open: bool,
    pub(crate) editor_open: bool,
    pub(crate) editor_search_query: String,
    /// Monotonic counter for color assignment (never resets on removal).
    pub(crate) next_color_idx: usize,
}

impl SpaghettiChartInstance {
    /// Restore chart settings before the caller resolves symbols and schedules
    /// data requests. The session is normalized separately with the current time.
    pub(crate) fn from_config(config: &crate::config::SpaghettiChartConfig) -> Self {
        let mut inst = Self::new_empty(config.id);
        inst.watchlist_preset_id = (!config.pair_mode)
            .then_some(config.watchlist_preset_id)
            .flatten();
        inst.interval = Timeframe::from_config_str(&config.timeframe);
        inst.pair_mode = config.pair_mode;
        inst.canvas.pair_ratio_mode = config.pair_mode;
        inst.pair_candle_mode = config.pair_candle_mode;
        inst.canvas.pair_candle_mode = config.pair_candle_mode;
        inst.canvas.color_mode = config.color_mode;
        inst.canvas.show_labels = config.show_labels;
        inst.canvas.active_session = config
            .anchor
            .as_deref()
            .and_then(spaghetti::Session::from_config_str);
        inst.session_granularity = config
            .anchor_granularity
            .as_deref()
            .and_then(Timeframe::from_config_str_opt);
        if let Some(window) = config.volatility_window
            && !inst.pair_mode
        {
            inst.enable_volatility(window);
        }
        inst.editor_open = false;
        inst
    }

    pub(crate) fn new_empty(id: SpaghettiChartId) -> Self {
        Self {
            id,
            health: Default::default(),
            watchlist_preset_id: None,
            canvas: spaghetti::SpaghettiCanvas::new(),
            interval: Timeframe::H1,
            pair_mode: false,
            pair_candle_mode: false,
            session_granularity: None,
            style_menu_open: false,
            editor_open: true,
            editor_search_query: String::new(),
            next_color_idx: 0,
        }
    }

    pub(crate) fn new_volatility(id: SpaghettiChartId) -> Self {
        let mut inst = Self::new_empty(id);
        inst.enable_volatility(spaghetti::VolatilityWindow::Days30);
        inst
    }

    fn enable_volatility(&mut self, window: spaghetti::VolatilityWindow) {
        self.interval = Timeframe::D1;
        self.session_granularity = None;
        self.canvas.active_session = None;
        self.canvas.volatility = Some(spaghetti::Volatility::new(window));
        self.canvas.reset_epoch = 1;
    }

    pub(crate) fn new_pair(id: SpaghettiChartId) -> Self {
        let mut inst = Self::new_empty(id);
        inst.pair_mode = true;
        inst.canvas.pair_ratio_mode = true;
        inst.pair_candle_mode = true;
        inst.canvas.pair_candle_mode = true;
        inst.interval = Timeframe::M5;
        inst.editor_open = true;
        inst
    }

    /// Create a clone for a detached window with fresh viewport/editor state.
    pub(crate) fn clone_for_detached_window(&self, id: SpaghettiChartId) -> Self {
        // The canvas cache is not Clone; create a fresh one.
        let mut canvas = spaghetti::SpaghettiCanvas::new();
        canvas.series = self.canvas.series.clone();
        canvas.volatility = self.canvas.volatility.clone();
        canvas.color_mode = self.canvas.color_mode;
        canvas.show_labels = self.canvas.show_labels;
        canvas.pair_ratio_mode = self.canvas.pair_ratio_mode;
        canvas.pair_candle_mode = self.canvas.pair_candle_mode;
        canvas.dotted_background = self.canvas.dotted_background;
        canvas.dotted_background_opacity = self.canvas.dotted_background_opacity;
        canvas.gradient_background = self.canvas.gradient_background;
        canvas.gradient_contrast = self.canvas.gradient_contrast;
        canvas.hollow_candle_mode = self.canvas.hollow_candle_mode;
        canvas.crosshair_style = self.canvas.crosshair_style;
        canvas.crosshair_guides_enabled = self.canvas.crosshair_guides_enabled;
        canvas.crosshair_scale = self.canvas.crosshair_scale;
        canvas.reset_epoch = self.canvas.reset_epoch;
        canvas.base_timestamp = self.canvas.base_timestamp;
        canvas.active_session = self.canvas.active_session;

        Self {
            id,
            health: self
                .health
                .iter()
                .map(|(symbol, health)| {
                    let mut health = health.clone();
                    health.pending = None;
                    health.ws_during_fetch.clear();
                    (symbol.clone(), health)
                })
                .collect(),
            watchlist_preset_id: self.watchlist_preset_id,
            canvas,
            interval: self.interval,
            pair_mode: self.pair_mode,
            pair_candle_mode: self.pair_candle_mode,
            session_granularity: self.session_granularity,
            style_menu_open: false,
            editor_open: false,
            editor_search_query: String::new(),
            next_color_idx: self.next_color_idx,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpaghettiCandleFetch {
    pub(crate) request_id: u64,
    pub(crate) start_ms: u64,
    pub(crate) end_ms: u64,
    pub(crate) chart_id: SpaghettiChartId,
    pub(crate) instance_epoch: u64,
    pub(crate) symbol: String,
    pub(crate) timeframe: Timeframe,
    pub(crate) source: crate::config::ChartBackfillSource,
    pub(crate) read_data_provider_generation: u64,
    pub(crate) hydromancer_key_generation: u64,
    pub(crate) session: Option<spaghetti::Session>,
    pub(crate) session_granularity: Option<Timeframe>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpaghettiWsCandleContext {
    pub(crate) chart_id: SpaghettiChartId,
    pub(crate) instance_epoch: u64,
    pub(crate) symbol: String,
    pub(crate) timeframe: Timeframe,
    pub(crate) source_context: crate::read_data_provider::MarketDataSourceContext,
    pub(crate) session: Option<spaghetti::Session>,
    pub(crate) session_granularity: Option<Timeframe>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AnchorGranularityOption {
    Auto,
    Manual(Timeframe),
}

impl std::fmt::Display for AnchorGranularityOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auto => write!(f, "Auto"),
            Self::Manual(tf) => write!(f, "{}", tf.label()),
        }
    }
}

impl TradingTerminal {
    pub(crate) fn spaghetti_fetch_plan(
        tf: Timeframe,
        session: Option<spaghetti::Session>,
        session_granularity: Option<Timeframe>,
        now_ms: u64,
    ) -> (Timeframe, u64) {
        let Some(start) = session.and_then(|session| session.start_ms(now_ms)) else {
            return (tf, now_ms.saturating_sub(tf.lookback_ms()));
        };
        let span = now_ms.saturating_sub(start);
        let granularity = session_granularity
            .filter(|tf| Self::spaghetti_session_granularity_fits(span, *tf))
            .unwrap_or_else(|| Self::spaghetti_auto_session_granularity(span));
        (granularity, start)
    }

    pub(crate) fn spaghetti_auto_session_granularity(span_ms: u64) -> Timeframe {
        if span_ms <= 12 * 60 * 60 * 1000 {
            Timeframe::M1
        } else if span_ms <= 3 * 24 * 60 * 60 * 1000 {
            Timeframe::M5
        } else if span_ms <= 14 * 24 * 60 * 60 * 1000 {
            Timeframe::M15
        } else if span_ms <= 90 * 24 * 60 * 60 * 1000 {
            Timeframe::H1
        } else if span_ms <= 365 * 24 * 60 * 60 * 1000 {
            Timeframe::H4
        } else {
            Timeframe::D1
        }
    }

    pub(crate) fn spaghetti_session_granularity_fits(span_ms: u64, tf: Timeframe) -> bool {
        let candle_count =
            span_ms.saturating_add(tf.duration_ms().saturating_sub(1)) / tf.duration_ms().max(1);
        candle_count <= SPAGHETTI_MAX_SESSION_CANDLES
    }

    pub(crate) fn spaghetti_effective_timeframe_for(
        interval: Timeframe,
        session: Option<spaghetti::Session>,
        session_granularity: Option<Timeframe>,
        now_ms: u64,
    ) -> Timeframe {
        Self::spaghetti_fetch_plan(interval, session, session_granularity, now_ms).0
    }

    pub(crate) fn normalize_spaghetti_session(inst: &mut SpaghettiChartInstance, now_ms: u64) {
        inst.canvas.base_timestamp = inst.canvas.active_session.and_then(|s| s.start_ms(now_ms));
        let Some(start) = inst.canvas.base_timestamp else {
            inst.canvas.active_session = None;
            return;
        };
        let span = now_ms.saturating_sub(start);
        if let Some(tf) = inst.session_granularity
            && !Self::spaghetti_session_granularity_fits(span, tf)
        {
            inst.session_granularity = None;
        }
    }

    pub(crate) fn refresh_spaghetti_session_anchor(inst: &mut SpaghettiChartInstance) {
        // Use wall-clock time for the session anchor so the open is correct
        // immediately at session start (e.g., 9:30 AM ET), not delayed until
        // the first completed candle arrives.
        inst.canvas.base_timestamp = inst
            .canvas
            .active_session
            .and_then(|s| s.start_ms(Self::now_ms()));
    }
}
