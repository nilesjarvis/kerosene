mod creation;
mod data;
mod detached;
mod editor;
mod pair;
mod session;
mod style;

use crate::app_state::TradingTerminal;
use crate::message::Message;

use iced::Task;

impl TradingTerminal {
    pub(crate) fn update_spaghetti(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::AddComparisonChart => self.add_comparison_chart(),
            Message::AddPairRatioChart => self.add_pair_ratio_chart(),
            Message::AddVolatilityChart => self.add_volatility_chart(),
            Message::VolatilityWindowChanged(id, window) => {
                if let Some(inst) = self.spaghetti_charts.get_mut(&id)
                    && let Some(volatility) = &mut inst.canvas.volatility
                    && volatility.window != window
                {
                    volatility.set_window(window, &inst.canvas.series);
                    inst.canvas.reset_epoch = inst.canvas.reset_epoch.saturating_add(1);
                    inst.canvas.cache.clear();
                    self.persist_config();
                }
                Task::none()
            }
            Message::SpaghettiReload(id) => self.reload_spaghetti_chart(id),
            Message::SpaghettiSwitchTimeframe(id, tf) => self.switch_spaghetti_timeframe(id, tf),
            Message::SpaghettiFetchRequested(request) => self.start_spaghetti_fetch(request),
            Message::SpaghettiCandlesLoaded(request, result) => {
                self.apply_spaghetti_candles_loaded(request, result)
            }
            Message::SpaghettiWsCandleUpdate(context, candle) => {
                self.apply_spaghetti_ws_candle_update(context, candle)
            }
            Message::SpaghettiWsCandleUnavailable(context, reason) => {
                if !self.spaghetti_ws_candle_context_is_current(&context) {
                    return Task::none();
                }
                if let Some(inst) = self.spaghetti_charts.get_mut(&context.chart_id) {
                    inst.health
                        .entry(context.symbol.clone())
                        .or_default()
                        .stream_error = Some(reason);
                }
                self.reload_spaghetti_chart_after_ws_lag(context)
            }
            Message::SpaghettiWsCandleLagged(context, _skipped) => {
                self.reload_spaghetti_chart_after_ws_lag(context)
            }
            Message::SpaghettiOpenEditor(id) => self.open_spaghetti_editor(id),
            Message::SpaghettiCloseEditor(id) => self.close_spaghetti_editor(id),
            Message::SpaghettiEditorSearchChanged(id, query) => {
                self.update_spaghetti_editor_search(id, query)
            }
            Message::SpaghettiAddSymbol(id, key) => self.add_spaghetti_symbol(id, key),
            Message::SpaghettiRemoveSymbol(id, symbol) => self.remove_spaghetti_symbol(id, symbol),
            Message::SpaghettiWatchlistPresetSelected(id, preset_id) => {
                self.select_spaghetti_watchlist_preset(id, preset_id)
            }
            Message::SpaghettiClearWatchlistPreset(id) => self.clear_spaghetti_watchlist_preset(id),
            Message::SpaghettiSetSession(id, session) => self.set_spaghetti_session(id, session),
            Message::SpaghettiSetSessionGranularityAuto(id) => {
                self.set_spaghetti_session_granularity_auto(id)
            }
            Message::SpaghettiResetView(id) => self.reset_spaghetti_view(id),
            Message::ToggleSpaghettiStyleMenu(id) => self.toggle_spaghetti_style_menu(id),
            Message::ToggleSpaghettiLabels(id) => self.toggle_spaghetti_labels(id),
            Message::SpaghettiSetColorMode(id, mode) => self.set_spaghetti_color_mode(id, mode),
            Message::PairSetCandleMode(id, enabled) => self.set_pair_candle_mode(id, enabled),
            Message::OpenDetachedSpaghettiChart(id) => self.open_detached_spaghetti_window(id),
            _ => Task::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Candle;
    use crate::config::{ChartBackfillSource, ReadDataProvider};
    use crate::pane_state::PaneKind;
    use crate::spaghetti::{Series, Session};
    use crate::spaghetti_state::{SpaghettiChartInstance, SpaghettiWsCandleContext};
    use crate::timeframe::Timeframe;
    use iced::{Color, widget::pane_grid};

    #[test]
    fn volatility_widget_opens_with_active_symbol_and_restores_its_own_window() {
        let mut terminal =
            TradingTerminal::boot_from_config(crate::config::KeroseneConfig::default()).0;
        terminal.active_symbol = "BTC".into();
        let id = terminal.next_spaghetti_id;
        let prior = terminal.common_chart_timeframe();
        assert_eq!(terminal.update(Message::AddVolatilityChart).units(), 1);
        assert!(terminal.spaghetti_is_docked(id));
        let chart = &terminal.spaghetti_charts[&id];
        assert!(!chart.editor_open);
        assert_eq!(chart.canvas.series[0].symbol, "BTC");
        assert_eq!(
            chart.canvas.volatility.as_ref().expect("volatility").window,
            crate::spaghetti::VolatilityWindow::Days30
        );
        assert_eq!(terminal.common_chart_timeframe(), prior);
        let window = crate::spaghetti::VolatilityWindow::Days90;
        let _ = terminal.update(Message::VolatilityWindowChanged(id, window));
        let layout = terminal.saved_layout_snapshot("RV".into());
        let _ = terminal.apply_layout(layout);
        let restored = &terminal.spaghetti_charts[&id];
        assert_eq!(
            restored
                .canvas
                .volatility
                .as_ref()
                .expect("restored RV")
                .window,
            window
        );
        assert_eq!(restored.canvas.series[0].symbol, "BTC");
        assert_eq!(restored.interval, Timeframe::D1);
        assert_eq!(
            crate::helpers::pane_title(&terminal, &PaneKind::SpaghettiChart(id)),
            "Volatility"
        );
    }

    #[test]
    fn weekend_expiry_reloads_only_the_affected_chart_once() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        // 2026-03-30 00:00 UTC
        let monday = 1_774_828_800_000;
        for (id, session) in [(7, Session::Weekend), (8, Session::UtcWeek)] {
            let mut chart = SpaghettiChartInstance::new_empty(id);
            chart.canvas.active_session = Some(session);
            chart.canvas.base_timestamp = session.start_ms(monday - 1);
            chart.canvas.series.push(loaded_series("BTC"));
            terminal.spaghetti_charts.insert(id, chart);
        }

        assert_eq!(terminal.expire_spaghetti_sessions(monday - 1).units(), 0);
        assert_eq!(terminal.expire_spaghetti_sessions(monday).units(), 1);
        let weekend = &terminal.spaghetti_charts[&7].canvas;
        assert_eq!(weekend.active_session, None);
        assert_eq!(weekend.base_timestamp, None);
        assert!(!weekend.series[0].loaded);
        let week = &terminal.spaghetti_charts[&8].canvas;
        assert_eq!(week.active_session, Some(Session::UtcWeek));
        assert!(week.series[0].loaded);
        assert_eq!(
            terminal.expire_spaghetti_sessions(monday + 1_000).units(),
            0
        );
    }

    #[test]
    fn spaghetti_candle_lagged_retains_chart_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(Series {
            symbol: "BTC".to_string(),
            display: "BTC".to_string(),
            candles: vec![Candle::test_ohlcv(
                1_000,
                61_000,
                [100.0, 100.0, 100.0, 100.0],
                1.0,
            )],
            color: Color::BLACK,
            loaded: true,
        });
        terminal.spaghetti_charts.insert(7, instance);

        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", None),
            2,
        ));

        assert_eq!(task.units(), 1);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(!series.candles.is_empty());
        assert!(series.loaded);
    }

    #[test]
    fn queued_spaghetti_candle_lags_repair_each_affected_series_once() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        instance.canvas.series.push(loaded_series("ETH"));
        terminal.spaghetti_charts.insert(7, instance);

        let first_task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", None),
            2,
        ));
        let second_task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "ETH", None),
            3,
        ));

        assert_eq!(first_task.units(), 1);
        assert_eq!(second_task.units(), 1);
        assert_eq!(
            terminal
                .update_spaghetti(Message::SpaghettiWsCandleLagged(
                    ws_context(&terminal, 7, "BTC", None),
                    2
                ))
                .units(),
            0
        );
        for series in &terminal.spaghetti_charts[&7].canvas.series {
            assert!(!series.candles.is_empty());
            assert!(series.loaded);
        }
    }

    #[test]
    fn stale_spaghetti_candle_lag_for_removed_symbol_does_not_reload_chart() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "ETH", None),
            2,
        ));

        assert_eq!(task.units(), 0);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());
    }

    #[test]
    fn stale_spaghetti_candle_lag_for_hidden_symbol_does_not_reload_chart() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.muted_tickers.insert("BTC".to_string());

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", None),
            2,
        ));

        assert_eq!(task.units(), 0);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());
    }

    #[test]
    fn stale_hydromancer_generation_does_not_update_spaghetti_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.hydromancer_key_generation = 2;
        terminal.chart_backfill_source = ChartBackfillSource::Hydromancer;

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.interval = Timeframe::H1;
        instance.canvas.series.push(Series {
            symbol: "BTC".to_string(),
            display: "BTC".to_string(),
            candles: Vec::new(),
            color: Color::BLACK,
            loaded: false,
        });
        terminal.spaghetti_charts.insert(7, instance);

        let request = crate::spaghetti_state::SpaghettiCandleFetch {
            request_id: 1,
            start_ms: 0,
            end_ms: 60_000,
            chart_id: 7,
            instance_epoch: terminal.spaghetti_instance_epoch,
            symbol: "BTC".to_string(),
            timeframe: Timeframe::H1,
            source: ChartBackfillSource::Hydromancer,
            read_data_provider_generation: terminal.read_data_provider_generation,
            hydromancer_key_generation: 1,
            session: None,
            session_granularity: None,
        };

        let _task = terminal.update_spaghetti(Message::SpaghettiCandlesLoaded(
            request,
            Ok(vec![Candle::test_flat(0, 100.0)]),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.candles.is_empty());
        assert!(!series.loaded);
    }

    #[test]
    fn stale_hyperliquid_generation_does_not_update_spaghetti_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.chart_backfill_source = ChartBackfillSource::Hyperliquid;

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.interval = Timeframe::H1;
        instance.canvas.series.push(Series {
            symbol: "BTC".to_string(),
            display: "BTC".to_string(),
            candles: Vec::new(),
            color: Color::BLACK,
            loaded: false,
        });
        terminal.spaghetti_charts.insert(7, instance);

        let request = crate::spaghetti_state::SpaghettiCandleFetch {
            request_id: 1,
            start_ms: 0,
            end_ms: 60_000,
            chart_id: 7,
            instance_epoch: terminal.spaghetti_instance_epoch,
            symbol: "BTC".to_string(),
            timeframe: Timeframe::H1,
            source: ChartBackfillSource::Hyperliquid,
            read_data_provider_generation: terminal.read_data_provider_generation,
            hydromancer_key_generation: terminal.hydromancer_key_generation,
            session: None,
            session_granularity: None,
        };

        terminal.bump_read_data_provider_generation();
        let _task = terminal.update_spaghetti(Message::SpaghettiCandlesLoaded(
            request,
            Ok(vec![Candle::test_flat(0, 100.0)]),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.candles.is_empty());
        assert!(!series.loaded);
    }

    #[test]
    fn stale_hydromancer_ws_generation_does_not_update_spaghetti_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.read_data_provider = ReadDataProvider::Hydromancer;
        terminal.hydromancer_api_key = "hydro-key".to_string().into();
        terminal.hydromancer_key_generation = 2;

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            ws_context(&terminal, 7, "BTC", Some(1)),
            Candle::test_flat(2_000, 110.0),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(series.candles.len(), 1);
        assert_eq!(series.candles[0].close, 100.0);
    }

    #[test]
    fn stale_hyperliquid_ws_generation_does_not_update_spaghetti_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);
        let stale_context = ws_context(&terminal, 7, "BTC", None);
        terminal.bump_read_data_provider_generation();

        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            stale_context,
            Candle::test_flat(2_000, 110.0),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(series.candles.len(), 1);
        assert_eq!(series.candles[0].close, 100.0);
    }

    #[test]
    fn stale_hydromancer_ws_lag_does_not_reload_spaghetti_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.read_data_provider = ReadDataProvider::Hydromancer;
        terminal.hydromancer_api_key = "hydro-key".to_string().into();
        terminal.hydromancer_key_generation = 2;

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", Some(1)),
            2,
        ));

        assert_eq!(task.units(), 0);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());
    }

    #[test]
    fn spaghetti_ws_update_gates_provider_source() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.hydromancer_key_generation = 2;

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            ws_context(&terminal, 7, "BTC", Some(2)),
            Candle::test_flat(2_000, 110.0),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(series.candles.len(), 1);
        assert_eq!(series.candles[0].close, 100.0);

        terminal.read_data_provider = ReadDataProvider::Hydromancer;
        terminal.hydromancer_api_key = "hydro-key".to_string().into();
        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            ws_context(&terminal, 7, "BTC", None),
            Candle::test_flat(3_000, 120.0),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(series.candles.len(), 2);
        assert_eq!(series.candles[1].close, 120.0);
    }

    #[test]
    fn spaghetti_ws_lag_gates_provider_source() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.hydromancer_key_generation = 2;

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", Some(2)),
            2,
        ));

        assert_eq!(task.units(), 0);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());

        terminal.read_data_provider = ReadDataProvider::Hydromancer;
        terminal.hydromancer_api_key = "hydro-key".to_string().into();
        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", None),
            2,
        ));

        assert_eq!(task.units(), 1);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());
    }

    #[test]
    fn stale_spaghetti_ws_timeframe_does_not_update_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.interval = Timeframe::M5;
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            ws_context(&terminal, 7, "BTC", None),
            Candle::test_flat(2_000, 110.0),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(series.candles.len(), 1);
        assert_eq!(series.candles[0].close, 100.0);
    }

    #[test]
    fn stale_spaghetti_ws_timeframe_lag_does_not_reload_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.interval = Timeframe::M5;
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", None),
            2,
        ));

        assert_eq!(task.units(), 0);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());
    }

    #[test]
    fn stale_spaghetti_ws_session_context_does_not_update_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.active_session = Some(Session::UtcDay);
        instance.session_granularity = Some(Timeframe::H1);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            ws_context(&terminal, 7, "BTC", None),
            Candle::test_flat(2_000, 110.0),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(series.candles.len(), 1);
        assert_eq!(series.candles[0].close, 100.0);
    }

    #[test]
    fn stale_spaghetti_ws_session_context_lag_does_not_reload_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.active_session = Some(Session::UtcDay);
        instance.session_granularity = Some(Timeframe::H1);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(
            ws_context(&terminal, 7, "BTC", None),
            2,
        ));

        assert_eq!(task.units(), 0);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());
    }

    #[test]
    fn stale_spaghetti_ws_session_granularity_does_not_update_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.active_session = Some(Session::UtcDay);
        instance.session_granularity = Some(Timeframe::H1);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let mut context = ws_context(&terminal, 7, "BTC", None);
        context.session = Some(Session::UtcDay);
        context.session_granularity = None;
        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            context,
            Candle::test_flat(2_000, 110.0),
        ));

        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(series.candles.len(), 1);
        assert_eq!(series.candles[0].close, 100.0);
    }

    #[test]
    fn stale_spaghetti_ws_session_granularity_lag_does_not_reload_series() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut instance = SpaghettiChartInstance::new_empty(7);
        instance.canvas.active_session = Some(Session::UtcDay);
        instance.session_granularity = Some(Timeframe::H1);
        instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, instance);

        let mut context = ws_context(&terminal, 7, "BTC", None);
        context.session = Some(Session::UtcDay);
        context.session_granularity = None;
        let task = terminal.update_spaghetti(Message::SpaghettiWsCandleLagged(context, 2));

        assert_eq!(task.units(), 0);
        let series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(series.loaded);
        assert!(!series.candles.is_empty());
    }

    #[test]
    fn detaching_loaded_spaghetti_series_reuses_cloned_data() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.detached_spaghetti_windows.clear();
        terminal.next_spaghetti_id = 8;

        let mut source = SpaghettiChartInstance::new_empty(7);
        source.canvas.series.push(loaded_series("BTC"));
        source.health.entry("BTC".into()).or_default().verified_ms =
            Some(TradingTerminal::now_ms());
        terminal.spaghetti_charts.insert(7, source);

        let task = terminal.open_detached_spaghetti_window(7);

        assert_eq!(task.units(), 1, "loaded clones should not refetch");
        let detached_id = terminal
            .detached_spaghetti_windows
            .values()
            .next()
            .expect("detached window state")
            .chart_id;
        let detached_series = &terminal.spaghetti_charts[&detached_id].canvas.series[0];
        assert!(detached_series.loaded);
        assert_eq!(detached_series.candles.len(), 1);
    }

    #[test]
    fn detaching_unloaded_spaghetti_series_starts_backfill() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();
        terminal.detached_spaghetti_windows.clear();
        terminal.next_spaghetti_id = 8;

        let mut source = SpaghettiChartInstance::new_empty(7);
        source.canvas.series.push(Series {
            symbol: "BTC".to_string(),
            display: "BTC".to_string(),
            candles: Vec::new(),
            color: Color::BLACK,
            loaded: false,
        });
        terminal.spaghetti_charts.insert(7, source);

        let task = terminal.open_detached_spaghetti_window(7);

        assert_eq!(task.units(), 2, "window open plus missing-series backfill");
    }

    #[test]
    fn layout_replacement_rejects_stale_spaghetti_candle_completion() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut old_instance = SpaghettiChartInstance::new_empty(7);
        old_instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, old_instance);
        terminal.panes = pane_grid::State::with_configuration(pane_grid::Configuration::Pane(
            PaneKind::SpaghettiChart(7),
        ));

        let stale_request = crate::spaghetti_state::SpaghettiCandleFetch {
            request_id: 1,
            start_ms: 0,
            end_ms: 60_000,
            chart_id: 7,
            instance_epoch: terminal.spaghetti_instance_epoch,
            symbol: "BTC".to_string(),
            timeframe: Timeframe::H1,
            source: terminal.chart_backfill_source,
            read_data_provider_generation: terminal.read_data_provider_generation,
            hydromancer_key_generation: terminal.hydromancer_key_generation,
            session: None,
            session_granularity: None,
        };
        let replacement_layout = terminal.saved_layout_snapshot("replacement".to_string());
        let _task = terminal.apply_layout(replacement_layout);

        let replacement_series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(!replacement_series.loaded);
        assert!(replacement_series.candles.is_empty());

        let _task = terminal.update_spaghetti(Message::SpaghettiCandlesLoaded(
            stale_request,
            Ok(vec![Candle::test_flat(2_000, 110.0)]),
        ));

        let replacement_series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert!(!replacement_series.loaded);
        assert!(replacement_series.candles.is_empty());
    }

    #[test]
    fn layout_replacement_rejects_stale_spaghetti_ws_candle() {
        let mut terminal = TradingTerminal::boot().0;
        terminal.spaghetti_charts.clear();

        let mut old_instance = SpaghettiChartInstance::new_empty(7);
        old_instance.canvas.series.push(loaded_series("BTC"));
        terminal.spaghetti_charts.insert(7, old_instance);
        terminal.panes = pane_grid::State::with_configuration(pane_grid::Configuration::Pane(
            PaneKind::SpaghettiChart(7),
        ));

        let stale_context = ws_context(&terminal, 7, "BTC", None);
        let replacement_layout = terminal.saved_layout_snapshot("replacement".to_string());
        let _task = terminal.apply_layout(replacement_layout);
        terminal
            .spaghetti_charts
            .get_mut(&7)
            .expect("replacement chart")
            .canvas
            .series[0] = loaded_series("BTC");

        let _task = terminal.update_spaghetti(Message::SpaghettiWsCandleUpdate(
            stale_context,
            Candle::test_flat(2_000, 110.0),
        ));

        let replacement_series = &terminal.spaghetti_charts[&7].canvas.series[0];
        assert_eq!(replacement_series.candles.len(), 1);
        assert_eq!(replacement_series.candles[0].close, 100.0);
    }

    fn loaded_series(symbol: &str) -> Series {
        Series {
            symbol: symbol.to_string(),
            display: symbol.to_string(),
            candles: vec![Candle::test_ohlcv(
                1_000,
                61_000,
                [100.0, 100.0, 100.0, 100.0],
                1.0,
            )],
            color: Color::BLACK,
            loaded: true,
        }
    }

    fn ws_context(
        terminal: &TradingTerminal,
        chart_id: u64,
        symbol: &str,
        hydromancer_key_generation: Option<u64>,
    ) -> SpaghettiWsCandleContext {
        SpaghettiWsCandleContext {
            chart_id,
            instance_epoch: terminal.spaghetti_instance_epoch,
            symbol: symbol.to_string(),
            timeframe: Timeframe::H1,
            source_context: crate::read_data_provider::MarketDataSourceContext {
                hydromancer_key_generation,
                ..terminal.market_data_source_context()
            },
            session: None,
            session_granularity: None,
        }
    }
}
