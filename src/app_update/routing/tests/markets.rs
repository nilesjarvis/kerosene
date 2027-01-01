use super::*;

#[test]
fn order_book_total_unit_toggle_reaches_market_route() {
    assert_route(Message::ToggleOrderBookTotalUnit(7), UpdateRoute::Market);
}

#[test]
fn updates_messages_reach_market_and_pane_routes() {
    use crate::market_state::updates::{UpdatesFilter, UpdatesSnapshot, UpdatesVenue};
    assert_route(Message::AddUpdatesPane, UpdateRoute::Panes);
    for message in [
        Message::UpdatesTick,
        Message::RefreshUpdates,
        Message::UpdatesFilterChanged(UpdatesFilter::All),
        Message::UpdatesVenueChanged(UpdatesVenue::Native),
        Message::UpdatesSearchChanged("BTC".into()),
        Message::UpdatesFavouritesChanged(true),
        Message::UpdatesToggleDetails(1_000, "BTC".into()),
        Message::UpdatesLoaded(
            7,
            Box::new(UpdatesSnapshot {
                parameters: Err("offline".into()),
                caps: Err("offline".into()),
            }),
        ),
        Message::UpdatesSaved(Ok(())),
    ] {
        assert_route(message, UpdateRoute::Market);
    }
}

#[test]
fn listings_messages_reach_the_market_and_pane_routes() {
    assert_route(Message::AddNewListingsPane, UpdateRoute::Panes);
    for message in [
        Message::ListingsTick,
        Message::RefreshListings,
        Message::ListingsFilterChanged(crate::market_state::listings::ListingsFilter::Spot),
        Message::ListingsLoaded(
            7,
            Box::new(crate::market_state::listings::ListingsSnapshot {
                perps: Err("offline".into()),
                spot: Err("offline".into()),
            }),
        ),
        Message::ListingsSaved(Ok(())),
    ] {
        assert_route(message, UpdateRoute::Market);
    }
}

#[test]
fn market_chart_feed_and_export_routes_stay_on_their_feature_modules() {
    let source_context = crate::read_data_provider::MarketDataSourceContext {
        provider: crate::config::ReadDataProvider::Hyperliquid,
        read_data_provider_generation: 0,
        hydromancer_key_generation: None,
    };

    assert_route(
        Message::ClearDrawingTool(7, crate::chart_state::ChartSurfaceId::Docked(7)),
        UpdateRoute::Annotations,
    );
    assert_route(
        Message::HydromancerKeyInputChanged(String::new().into()),
        UpdateRoute::Feed,
    );
    assert_route(
        Message::XFeedAccessTokenChanged(String::new().into()),
        UpdateRoute::Feed,
    );
    assert_route(
        Message::XFeedOAuthClientIdChanged(String::new().into()),
        UpdateRoute::Feed,
    );
    assert_route(
        Message::XFeedRefreshTokenChanged(String::new().into()),
        UpdateRoute::Feed,
    );
    assert_route(Message::XFeedConnect, UpdateRoute::Feed);
    assert_route(
        Message::XAccessTokenRefreshed(
            1,
            crate::message::XAccessTokenRefreshMessageResult::new(Err(String::new())),
        ),
        UpdateRoute::Feed,
    );
    assert_route(Message::RefreshXFeed(0), UpdateRoute::Feed);
    assert_route(
        Message::XProfileImageLoaded(
            1,
            crate::message::XProfileImageMessageResult::new(Ok(Vec::new())),
        ),
        UpdateRoute::Feed,
    );
    assert_route(Message::RefreshHeatmap, UpdateRoute::Hyperdash);
    assert_route(
        Message::ReadDataProviderChanged(crate::config::ReadDataProvider::Hydromancer),
        UpdateRoute::Preferences,
    );
    assert_route(
        Message::ToggleHydromancerRealtimePositionPnl(true),
        UpdateRoute::Preferences,
    );
    assert_route(Message::OpenDetachedChart(7), UpdateRoute::Chart);
    assert_route(
        Message::OpenDetachedChartForSymbol("ETH".into()),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartWsCandleUnavailable(
            7,
            "BTC".into(),
            "1m".into(),
            source_context,
            "quiet".into(),
        ),
        UpdateRoute::Chart,
    );
    let comparison = crate::spaghetti_state::SpaghettiCandleFetch {
        request_id: 1,
        chart_id: 7,
        instance_epoch: 0,
        symbol: "BTC".into(),
        timeframe: crate::timeframe::Timeframe::M1,
        source: crate::config::ChartBackfillSource::Hyperliquid,
        read_data_provider_generation: 0,
        hydromancer_key_generation: 0,
        start_ms: 1,
        end_ms: 60_000,
        session: None,
        session_granularity: None,
    };
    assert_route(
        Message::SpaghettiFetchRequested(comparison),
        UpdateRoute::Spaghetti,
    );
    let comparison_context = crate::spaghetti_state::SpaghettiWsCandleContext {
        chart_id: 7,
        instance_epoch: 0,
        symbol: "BTC".into(),
        timeframe: crate::timeframe::Timeframe::M1,
        source_context,
        session: None,
        session_granularity: None,
    };
    assert_route(
        Message::SpaghettiWsCandleUnavailable(comparison_context, "quiet".into()),
        UpdateRoute::Spaghetti,
    );

    assert_route(Message::OpenQuickTradeEditor(7), UpdateRoute::Chart);
    assert_route(Message::QuickTradeActionAdded, UpdateRoute::Chart);
    assert_route(Message::SaveQuickTradeActions, UpdateRoute::Chart);
    assert_route(
        Message::ChartOpenInterestCapsLoaded("xyz".to_string(), Ok(Default::default())),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartOpenInterestCapStatusLoaded("xyz".to_string(), Ok(Default::default())),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartOpenInterestCapStream(
            crate::chart_state::OpenInterestCapStreamEvent::Unavailable,
        ),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartWsAssetCtxLagged(7, "BTC".to_string(), source_context, 9),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartAssetContextRestFetched(7, "xyz:NVDA".to_string(), Ok(None)),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartSpotAssetContextsRestFetched(vec![(7, "@107".to_string())], Ok(Vec::new())),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartPriceChangeHistoryLoaded(
            crate::chart_state::PriceChangeHistoryRequest {
                symbol: "BTC".to_string(),
                context: crate::chart_state::ChartBackfillRequestContext::new(
                    crate::config::ChartBackfillSource::Hyperliquid,
                    0,
                    0,
                ),
                start_ms: 0,
                end_ms: 60_000,
            },
            Ok(Vec::new()),
        ),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::OpenChartEarningsFiling(7, crate::chart_state::ChartSurfaceId::Docked(7), 2_000),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartEarningsFilingSummaryLoaded(
            "1045810:0001045810-26-000051:nvda-20260520.htm".to_string(),
            1,
            Box::new(Err(String::new())),
        ),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartEarningsFilingOpenResult(Ok(())),
        UpdateRoute::Chart,
    );
    let cache_request = crate::chart_state::CandleFetchRequest {
        chart_id: 7,
        symbol: "BTC".to_string(),
        timeframe: crate::timeframe::Timeframe::H1,
        mode: crate::chart_state::CandleFetchMode::Refresh,
        source: crate::config::ChartBackfillSource::Hyperliquid,
        read_data_provider_generation: 0,
        hydromancer_key_generation: 0,
        start_ms: 0,
        end_ms: 1,
        attempt: 0,
    };
    assert_route(
        Message::ChartCachedCandlesLoaded(
            cache_request,
            crate::chart_state::CandleCacheTarget::Primary,
            Ok(None),
        ),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ChartHudControlChanged(
            7,
            crate::chart_state::ChartSurfaceId::Docked(7),
            crate::sound::HudUiSound::ModeMarket,
            true,
        ),
        UpdateRoute::Chart,
    );
    assert_route(
        Message::ToggleChartHudUiSounds(true),
        UpdateRoute::Preferences,
    );
    assert_route(
        Message::ToggleChartGradientBackground(true),
        UpdateRoute::Preferences,
    );
    assert_route(
        Message::OpenChartScreenshot(7, crate::chart_state::ChartSurfaceId::Docked(7)),
        UpdateRoute::ChartScreenshot,
    );
    assert_route(
        Message::ChartScreenshotCaptured(3, 7, Err("renderer unavailable".to_string())),
        UpdateRoute::ChartScreenshot,
    );
    assert_route(
        Message::ToggleChartScreenshotObscurePositionEntry(true),
        UpdateRoute::ChartScreenshot,
    );
    assert_route(
        Message::ToggleChartScreenshotHidePositionsAndOrders(true),
        UpdateRoute::ChartScreenshot,
    );
    assert_route(
        Message::OutcomeMarketGroupToggled("question:19".to_string()),
        UpdateRoute::Market,
    );
    assert_route(
        Message::OutcomeVenueFilterChanged(Some("skew".to_string())),
        UpdateRoute::Market,
    );
    assert_route(Message::OutcomeRulesToggled(65), UpdateRoute::Market);
    assert_route(
        Message::TickerTapeVixLoaded(1, Err("unavailable".into())),
        UpdateRoute::Market,
    );
    assert_route(
        Message::TickerTapeExchangeStatsLoaded(
            1,
            10,
            Ok(crate::api::ExchangeStats {
                volume_24h_notional_usd: 4_250_000_000.0,
                open_interest_notional_usd: 11_750_000_000.0,
            }),
        ),
        UpdateRoute::Market,
    );
    assert_route(
        Message::OrderBookWsBookLagged {
            id: 7,
            coin: "BTC".to_string(),
            sigfigs: (Some(5), None),
            source_context,
            skipped: 9,
        },
        UpdateRoute::Market,
    );
    assert_route(
        Message::OrderBookWsAssetCtxLagged {
            id: 7,
            coin: "BTC".to_string(),
            source_context,
            skipped: 9,
        },
        UpdateRoute::Market,
    );
    assert_route(
        Message::PositioningInfoWsAssetCtxLagged("BTC".to_string(), source_context, 9),
        UpdateRoute::Market,
    );
    assert_route(
        Message::PositioningInfoEntryMinChanged(7, "20".to_string()),
        UpdateRoute::Market,
    );
    assert_route(
        Message::PositioningInfoEntryMaxChanged(7, "30".to_string()),
        UpdateRoute::Market,
    );
    assert_route(
        Message::ApplyPositioningInfoEntryRange(7),
        UpdateRoute::Market,
    );
    assert_route(Message::AddSessionDataPane, UpdateRoute::Market);
    assert_route(Message::RefreshSessionData(3), UpdateRoute::Market);
    assert_route(
        Message::SessionDataLookbackChanged(
            3,
            crate::session_data_state::SessionDataLookback::EightWeeks,
        ),
        UpdateRoute::Market,
    );
}

#[test]
fn global_chart_timeframe_reaches_chart_route() {
    assert_route(
        Message::AllChartsSwitchTimeframe(crate::timeframe::Timeframe::H4),
        UpdateRoute::Chart,
    );
}

#[test]
fn moving_average_period_edits_reach_chart_route() {
    assert_route(
        Message::ChartMovingAveragePeriodChanged(
            7,
            crate::chart_indicator::ChartIndicatorId::TfEma50,
            "21".into(),
        ),
        UpdateRoute::Chart,
    );
}

#[test]
fn ema_cloud_actions_reach_chart_route() {
    use crate::config::{EmaCloudColor, EmaCloudPeriod, EmaCloudTimeframe};
    let request = crate::chart_state::MacroCandleRequest {
        request_id: 1,
        symbol: "BTC".into(),
        timeframe: crate::timeframe::Timeframe::H1,
        period: 50,
        start_ms: 1,
        end_ms: 2,
    };
    for message in [
        Message::MacroCandlesCached(request.clone(), vec![]),
        Message::MacroCandlesLoaded(request, Ok(vec![])),
        Message::ChartEmaCloudAdded(7),
        Message::ChartEmaCloudRemoved(7, 1),
        Message::ChartEmaCloudToggled(7, 1),
        Message::ChartEmaCloudPeriodChanged(7, 1, EmaCloudPeriod::Fast, "9".into()),
        Message::ChartEmaCloudTimeframeChanged(7, 1, EmaCloudTimeframe::Day),
        Message::ChartEmaCloudColorChanged(7, 1, EmaCloudColor::Primary),
        Message::ChartEmaCloudOpacityChanged(7, 1, 25),
    ] {
        assert_route(message, UpdateRoute::Chart);
    }
}

#[test]
fn trade_feed_messages_reach_the_trade_feed_route() {
    for message in [
        Message::AddTradeFeedPane,
        Message::TradeFeedTogglePicker(1),
        Message::TradeFeedToggleGrouping(1),
        Message::TradeFeedMinimumChanged(1, "10k".into()),
        Message::TradeFeedToggleSizeUnit(1),
        Message::TradeFeedToggleContext(1),
        Message::TradeFeedRetryContext(1),
        Message::TradeFeedSearchChanged(1, "BTC".into()),
        Message::TradeFeedSetMode(1, crate::config::OrderBookSymbolModeConfig::Active),
        Message::TradeFeedStream(
            1,
            2,
            "BTC".into(),
            crate::trade_feed_state::TradeFeedEvent::Reconnecting,
        ),
    ] {
        assert_route(message, UpdateRoute::TradeFeed);
    }
}

#[test]
fn book_inspector_actions_and_stream_results_reach_market_route() {
    let id = iced::window::Id::unique();
    let selection = crate::market_state::book_inspector::Selection {
        price: 100.0,
        tick: 1.0,
        is_bid: Some(true),
        page: 0,
        revision: 0,
    };
    for message in [
        Message::InspectBookBlock { id: 7, selection },
        Message::BookInspectorPage(id, 1),
        Message::RetryBookInspector(id),
        Message::BookInspectorEvent(
            id,
            0,
            0,
            crate::market_state::book_inspector::InspectorEvent::Status(
                crate::market_state::book_inspector::InspectorStatus::Synchronizing,
            ),
        ),
    ] {
        assert_route(message, UpdateRoute::Market);
    }
}
