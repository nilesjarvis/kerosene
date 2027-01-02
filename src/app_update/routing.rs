use crate::message::Message;

// ---------------------------------------------------------------------------
// Update Routing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum UpdateRoute {
    Account,
    Agent,
    Alfred,
    Annotations,
    Calendar,
    Canvas,
    Chart,
    ChartScreenshot,
    Chrome,
    CombinedPortfolio,
    Console,
    Feed,
    TradeFeed,
    Hyperdash,
    Journal,
    Layout,
    Market,
    OpenRouter,
    Order,
    PaneInteractions,
    Panes,
    PortfolioIncome,
    Preferences,
    Screener,
    Settings,
    Spaghetti,
    WalletCluster,
    WalletTracker,
    Window,
}

pub(super) fn message_route(message: &Message) -> UpdateRoute {
    match message {
        Message::AddTradeFeedPane
        | Message::TradeFeedTogglePicker(_)
        | Message::TradeFeedToggleGrouping(_)
        | Message::TradeFeedMinimumChanged(_, _)
        | Message::TradeFeedToggleSizeUnit(_)
        | Message::TradeFeedToggleContext(_)
        | Message::TradeFeedRetryContext(_)
        | Message::TradeFeedSearchChanged(_, _)
        | Message::TradeFeedSetMode(_, _)
        | Message::TradeFeedStream(_, _, _, _) => UpdateRoute::TradeFeed,
        Message::OpenConsoleWindow
        | Message::ConsoleTick
        | Message::ConsoleTogglePause
        | Message::ConsoleProviderChanged(_)
        | Message::ConsoleFilterChanged(_)
        | Message::ConsolePageChanged(_)
        | Message::ConsoleScrolled(_)
        | Message::ConsoleClear => UpdateRoute::Console,

        Message::OpenAgentWindow
        | Message::AgentInputChanged(_)
        | Message::AgentSubmit
        | Message::AgentPnlCardBrowse
        | Message::AgentPnlCardDropped(_, _)
        | Message::AgentPnlCardHoverChanged(_, _)
        | Message::AgentPnlCardLoaded(_, _)
        | Message::AgentPnlCardRemove
        | Message::AgentSnapshotPrepared(_, _, _)
        | Message::AgentRuntimeEvent(_)
        | Message::AgentStreamTick
        | Message::AgentAbort
        | Message::AgentCopyResponse(_)
        | Message::AgentRegenerateResponse(_)
        | Message::AgentToggleToolTrace(_)
        | Message::AgentToggleReasoning(_)
        | Message::AgentFollowUpSelected(_)
        | Message::AgentNewChat
        | Message::AgentSelectSession(_)
        | Message::AgentToggleSidebar
        | Message::AgentProviderChanged(_)
        | Message::AgentLocalServerDetected(_, _)
        | Message::AgentToggleModelPicker
        | Message::AgentModelSearchChanged(_)
        | Message::AgentRefreshModels
        | Message::AgentModelCatalogLoaded(_, _)
        | Message::AgentSessionsSaved(_, _)
        | Message::AgentOpenLink(_)
        | Message::AgentLinkOpened(_) => UpdateRoute::Agent,

        Message::CreateCanvas | Message::OpenCanvas(_) => UpdateRoute::Canvas,

        Message::LayoutInputChanged(_)
        | Message::SaveLayout(_)
        | Message::LoadLayout(_)
        | Message::LoadBuiltInLayout(_)
        | Message::OpenBuiltInLayoutInCanvas(_)
        | Message::BuiltInLayoutContextsLoaded(_, _, _)
        | Message::DeleteLayout(_)
        | Message::UpdateActiveLayout
        | Message::LayoutRenameToggled(_)
        | Message::LayoutRenameChanged(_)
        | Message::LayoutRenameSubmitted(_)
        | Message::ExportLayout(_)
        | Message::ImportLayout
        | Message::ExportWalletLabels
        | Message::ImportWalletLabels
        | Message::LayoutExported(_)
        | Message::LayoutImported(_)
        | Message::WalletLabelsExported(_)
        | Message::WalletLabelsImported(_) => UpdateRoute::Layout,

        Message::PaneResized(_, _)
        | Message::PaneDragged(_, _)
        | Message::PaneClicked(_, _)
        | Message::ClosePane(_, _) => UpdateRoute::PaneInteractions,

        Message::SwitchBottomTab(_, _, _)
        | Message::CloseAllMenus
        | Message::ToggleAddWidgetMenu(_)
        | Message::ToggleLayoutMenu
        | Message::ToggleTickerTape
        | Message::BeginWidgetPlacement(_)
        | Message::WidgetPlacementHovered(_, _, _)
        | Message::WidgetPlacementExited(_, _)
        | Message::PlaceWidget(_, _, _)
        | Message::CancelWidgetPlacement
        | Message::AddPositionsHistoryPane
        | Message::AddPortfolioPane
        | Message::AddIncomePane
        | Message::AddTradingJournal
        | Message::AddCalendarPane
        | Message::AddLiquidationsPane
        | Message::AddLiquidationsDistributionPane
        | Message::AddAdvancedOrdersPane
        | Message::AddOrderEntryPane
        | Message::AddTrackedTradesPane
        | Message::AddTelegramFeedPane
        | Message::AddCompactWalletTrackerPane
        | Message::AddXFeedPane
        | Message::AddOutcomesPane
        | Message::AddNewListingsPane
        | Message::AddUpdatesPane
        | Message::AddHypeEtfsPane
        | Message::AddHypeUnstakingQueuePane => UpdateRoute::Panes,

        Message::ToggleHidePnl
        | Message::SetTradeHistoryAggregation(_)
        | Message::TickerTapeTick
        | Message::ToggleIncomeAlerts
        | Message::ToggleLiquidationAlerts
        | Message::ToggleTrackedTradeAlerts
        | Message::ToggleTrackedTradeAggregation
        | Message::ToggleTrackedTradeSettingsMenu
        | Message::ToggleLiquidationFeedAggregation
        | Message::ToggleLiquidationChart
        | Message::ToggleLiquidationSummary
        | Message::ToggleLiquidationFollow
        | Message::ToggleLiquidationSettingsMenu
        | Message::LiquidationAlertThresholdChanged(_)
        | Message::SaveLiquidationAlertThreshold
        | Message::DismissToast(_)
        | Message::ToastAnimationTick
        | Message::CopyToClipboard(_)
        | Message::WalletAddressActionsHovered(_)
        | Message::WalletAddressActionsExited(_)
        | Message::NoOp
        | Message::TickToastCleanup
        | Message::SpinnerTick
        | Message::StatusBarTick
        | Message::ConfigSaved(_)
        | Message::CalendarImpactFilterChanged(_)
        | Message::CalendarWindowFilterChanged(_)
        | Message::EnterApplication
        | Message::ToggleSound
        | Message::ToggleMarketSessionAlerts
        | Message::ToggleDesktopNotifications => UpdateRoute::Chrome,

        Message::OrderPriceChanged(_)
        | Message::SetMidPrice
        | Message::OrderBookPriceSelected { .. }
        | Message::OrderQuantityChanged(_)
        | Message::ToggleOrderDenomination
        | Message::OrderPercentageChanged(_)
        | Message::PrefillOutcomeSell(_)
        | Message::SetOrderKind(_)
        | Message::ToggleReduceOnly
        | Message::ToggleOrderLeverageDropdown
        | Message::OrderLeverageInputChanged(_)
        | Message::SetOrderLeverageCross(_)
        | Message::SubmitOrderLeverage(_)
        | Message::OrderLeverageResult { .. }
        | Message::TogglePresetsMenu
        | Message::TogglePresetCurrency
        | Message::TogglePresetEditMode
        | Message::EditPresetStart(_, _, _)
        | Message::EditPresetChanged(_)
        | Message::EditPresetSave(_, _)
        | Message::ExecutePreset { .. }
        | Message::RecheckTicketOrderStatus(_)
        | Message::DismissOrderStatus
        | Message::PlaceOrder { .. }
        | Message::OrderResult { .. }
        | Message::CancelOrder { .. }
        | Message::CancelResult { .. }
        | Message::CancelOrderStatusLoaded { .. }
        | Message::ToggleCloseMenu(_)
        | Message::OpenPositionTpsl(..)
        | Message::ClosePositionTpsl
        | Message::PositionTpslInputChanged(..)
        | Message::SubmitPositionTpsl
        | Message::CheckPositionTpsl
        | Message::PositionTpslResult { .. }
        | Message::PositionTpslChecked { .. }
        | Message::ClosePosition { .. }
        | Message::ClosePositionResult { .. }
        | Message::NukePositions
        | Message::NukeResult { .. }
        | Message::NukePlacementStatusLoaded { .. }
        | Message::OneShotPlacementStatusLoaded { .. }
        | Message::StartChase { .. }
        | Message::StopChase
        | Message::StopChaseById(_)
        | Message::StopAllAdvancedOrders
        | Message::TwapDurationChanged(_)
        | Message::TwapSlicesChanged(_)
        | Message::TwapMinPriceChanged(_)
        | Message::TwapMaxPriceChanged(_)
        | Message::TwapRandomizeToggled(_)
        | Message::StartTwap { .. }
        | Message::StopTwap(_)
        | Message::TwapTick
        | Message::TwapBookUpdate { .. }
        | Message::TwapBookLagged { .. }
        | Message::TwapSliceResult { .. }
        | Message::TwapUnexpectedCancelResult { .. }
        | Message::TwapUnexpectedCancelRetryDue { .. }
        | Message::TwapOrderStatusLoaded { .. }
        | Message::OpenTwapDetails(_)
        | Message::OpenAdvancedOrderHistory(_)
        | Message::ChaseInitialBookLoaded { .. }
        | Message::ChaseBookUpdate { .. }
        | Message::ChaseBookLagged { .. }
        | Message::ChaseRepriceTick
        | Message::ChaseRepriceSnapshotLoaded { .. }
        | Message::ChasePlaceResult { .. }
        | Message::ChaseModifyResult { .. }
        | Message::ChaseCancelResult { .. }
        | Message::ChaseOrderStatusLoaded { .. }
        | Message::ChaseOrderOidStatusLoaded { .. }
        | Message::OpenQuickOrder(_, _, _, _, _, _, _)
        | Message::QuickOrderQtyChanged(_, _)
        | Message::QuickOrderPercentageChanged(_, _)
        | Message::QuickOrderToggleDenomination(_)
        | Message::QuickOrderToggleType(_)
        | Message::CloseQuickOrder(_)
        | Message::SubmitQuickOrder { .. }
        | Message::QuickOrderResult { .. }
        | Message::SubmitQuickTradeOrder(_)
        | Message::QuickTradeOrderResult { .. }
        | Message::SubmitHudOrder(_)
        | Message::HudOrderResult { .. }
        | Message::EscapePressed(_)
        | Message::MoveOrderDragStarted { .. }
        | Message::MoveOrder { .. }
        | Message::MoveOrderModifyResult { .. }
        | Message::MoveOrderStatusLoaded { .. }
        | Message::ChaseRestingOrder { .. } => UpdateRoute::Order,

        Message::ToggleFavourite(_)
        | Message::TickerTapeRefreshTick
        | Message::TickerTapeContextsLoaded(_, _, _, _)
        | Message::TickerTapeExchangeStatsLoaded(_, _, _)
        | Message::TickerTapeVixLoaded(_, _)
        | Message::SymbolsLoaded(_)
        | Message::ExchangeSymbolsRefreshTick
        | Message::LiveWatchlistSortChanged(_, _)
        | Message::LiveWatchlistColumnToggled(_, _, _)
        | Message::LiveWatchlistEmaPeriodInputChanged(_, _)
        | Message::LiveWatchlistEmaPeriodApplied(_)
        | Message::LiveWatchlistEmaTimeframeChanged(_, _)
        | Message::LiveWatchlistEmaLoaded(_, _, _)
        | Message::ToggleLiveWatchlistSettings(_)
        | Message::AddOrderBookPane
        | Message::AddLiveWatchlistPane
        | Message::AddPositioningInfoPane
        | Message::PositioningInfoPageChanged(_, _)
        | Message::PositioningInfoSearchChanged(_, _)
        | Message::TogglePositioningInfoSymbolPicker(_)
        | Message::PositioningInfoSymbolSelected(_, _)
        | Message::PositioningInfoSideChanged(_, _)
        | Message::PositioningInfoSortChanged(_, _)
        | Message::PositioningInfoEntryMinChanged(_, _)
        | Message::PositioningInfoEntryMaxChanged(_, _)
        | Message::ApplyPositioningInfoEntryRange(_)
        | Message::PositioningInfoChangeTimeframeChanged(_, _)
        | Message::ClearPositioningInfoFilters(_)
        | Message::RefreshPositioningInfoPane(_)
        | Message::RefreshPositioningInfo
        | Message::PositioningInfoWsAssetCtxUpdate(_, _, _)
        | Message::PositioningInfoWsAssetCtxLagged(_, _, _)
        | Message::PositioningInfoLoaded(_, _, _)
        | Message::PositioningInfoChangeLoaded(_, _, _)
        | Message::LiveWatchlistSearchChanged(_, _)
        | Message::LiveWatchlistAddSymbol(_, _)
        | Message::LiveWatchlistRemoveSymbol(_, _)
        | Message::LiveWatchlistPresetSelected(_, _)
        | Message::LiveWatchlistCreatePreset(_)
        | Message::WatchlistPresetNameChanged(_, _)
        | Message::WatchlistPresetDelete(_)
        | Message::LiveWatchlistRefreshTick
        | Message::LiveWatchlistContextsLoaded(_, _, _, _)
        | Message::LiveWatchlistHistoryLoaded(_, _, _, _)
        | Message::SymbolSearchChanged(_)
        | Message::SymbolSearchSortChanged(_)
        | Message::SymbolSearchMarketFilterChanged(_)
        | Message::SymbolSearchHip3DexFilterChanged(_)
        | Message::SymbolSearchContextsLoaded(_, _, _, _)
        | Message::OutcomeSearchChanged(_)
        | Message::OutcomeVenueFilterChanged(_)
        | Message::OutcomeRulesToggled(_)
        | Message::OutcomeMarketGroupToggled(_)
        | Message::OutcomeVolumesLoaded(_, _, _)
        | Message::ListingsTick
        | Message::RefreshListings
        | Message::ListingsFilterChanged(_)
        | Message::ListingsLoaded(_, _)
        | Message::ListingsSaved(_)
        | Message::UpdatesTick
        | Message::RefreshUpdates
        | Message::UpdatesFilterChanged(_)
        | Message::UpdatesVenueChanged(_)
        | Message::UpdatesSearchChanged(_)
        | Message::UpdatesFavouritesChanged(_)
        | Message::UpdatesToggleDetails(_, _)
        | Message::UpdatesLoaded(_, _)
        | Message::UpdatesSaved(_)
        | Message::RefreshHypeEtfs
        | Message::HypeEtfsRefreshTick
        | Message::HypeEtfsViewChanged(_)
        | Message::HypeEtfsLoaded(_, _)
        | Message::RefreshHypeUnstakingQueue
        | Message::HypeUnstakingQueueRefreshTick
        | Message::HypeUnstakingWindowChanged(_)
        | Message::HypeUnstakingAmountFilterChanged(_)
        | Message::HypeUnstakingSortChanged(_)
        | Message::ToggleHypeUnstakingMineOnly
        | Message::ClearHypeUnstakingFilters
        | Message::HypeUnstakingQueueLoaded(_, _)
        | Message::AddSessionDataPane
        | Message::SessionDataSearchChanged(_, _)
        | Message::ToggleSessionDataSymbolPicker(_)
        | Message::SessionDataSymbolSelected(_, _)
        | Message::SessionDataLookbackChanged(_, _)
        | Message::RefreshSessionData(_)
        | Message::SessionDataCandlesLoaded(_, _)
        | Message::SymbolSelected(_)
        | Message::BookLoaded { .. }
        | Message::OrderBookWsAssetCtxUpdate { .. }
        | Message::OrderBookWsAssetCtxLagged { .. }
        | Message::WsBookUpdate { .. }
        | Message::OrderBookWsBookLagged { .. }
        | Message::InspectBookBlock { .. }
        | Message::BookInspectorEvent(..)
        | Message::BookInspectorPage(..)
        | Message::RetryBookInspector(_)
        | Message::SetBookTickSize(_, _)
        | Message::ToggleOrderBookSettings(_)
        | Message::ToggleOrderBookCenterOnMid(_)
        | Message::ToggleOrderBookReverseSide(_)
        | Message::ToggleOrderBookTotalUnit(_)
        | Message::ToggleOrderBookSpreadChart(_)
        | Message::OrderBookSpreadChartResize(_, _)
        | Message::OrderBookSearchChanged(_, _)
        | Message::OrderBookSetMode(_, _)
        | Message::SetOrderBookDisplayMode(_, _) => UpdateRoute::Market,

        Message::ThemeChanged(_)
        | Message::DisplayTimeZoneChanged(_)
        | Message::UiScaleChanged(_)
        | Message::ToggleWindowTransparency(_)
        | Message::ToggleWindowBackgroundBlur(_)
        | Message::WindowBackgroundOpacityChanged(_)
        | Message::ToggleChartDottedBackground(_)
        | Message::ChartDottedBackgroundOpacityChanged(_)
        | Message::ToggleChartGradientBackground(_)
        | Message::ChartGradientContrastChanged(_)
        | Message::ChartHollowCandleModeChanged(_)
        | Message::ChartSeriesStyleChanged(_)
        | Message::ToggleChartFisheye(_)
        | Message::ChartFisheyeStrengthChanged(_)
        | Message::ToggleChartChromaticAberration(_)
        | Message::ChartChromaticAberrationStrengthChanged(_)
        | Message::ToggleChartEdgeBlur(_)
        | Message::ChartEdgeBlurStrengthChanged(_)
        | Message::ChartCrosshairStyleChanged(_)
        | Message::ToggleChartCrosshairGuides(_)
        | Message::ChartCrosshairScaleChanged(_)
        | Message::ToastPositionChanged(_)
        | Message::ToggleToastAnimations(_)
        | Message::ChartHudReadoutToggled(_, _)
        | Message::ChartHudOrderSoundChanged(_)
        | Message::ChartHudOrderSoundVolumeChanged(_)
        | Message::ImportChartHudOrderSound
        | Message::ChartHudOrderSoundImported(_)
        | Message::TestChartHudOrderSound
        | Message::ToggleChartHudUiSounds(_)
        | Message::ReadDataProviderChanged(_)
        | Message::ToggleHydromancerRealtimePositionPnl(_)
        | Message::AlfredPopupScaleChanged(_)
        | Message::DisplayFontChanged(_)
        | Message::MonospaceFontChanged(_)
        | Message::ImportDisplayFont
        | Message::DisplayFontImported(_)
        | Message::ImportMonospaceFont
        | Message::MonospaceFontImported(_)
        | Message::PaneBorderThicknessChanged(_)
        | Message::TogglePaneDividers(_)
        | Message::ToggleActiveSymbolHighlight(_)
        | Message::PaneCornerRadiusChanged(_)
        | Message::ToggleOuterWidgetBorder(_)
        | Message::DefaultWidgetPaddingChanged(_)
        | Message::FocusedWidgetPaddingChanged(_)
        | Message::ResetFocusedWidgetPadding
        | Message::ToggleCustomWindowChrome(_)
        | Message::MutedTickerInputChanged(_)
        | Message::MuteTicker
        | Message::UnmuteTicker(_)
        | Message::MarketUniverseChanged(_)
        | Message::DisplayDenominationChanged(_)
        | Message::MarketSlippageInputChanged(_)
        | Message::SaveMarketSlippage
        | Message::ToggleOptimisticAccountUpdates(_)
        | Message::StartRecordingHotkey(_)
        | Message::ClearHotkey(_)
        | Message::KeyboardEvent(_, _, _)
        | Message::ExecuteHotkey(_) => UpdateRoute::Preferences,

        Message::ToggleAlfred
        | Message::CloseAlfred
        | Message::AlfredQueryChanged(_)
        | Message::AlfredSelectionMoved(_)
        | Message::AlfredSubmit
        | Message::AlfredCommandSelected(_) => UpdateRoute::Alfred,

        Message::OpenScreenerWindow
        | Message::RefreshScreener
        | Message::ForceRefreshScreener
        | Message::RefreshScreenerHistory
        | Message::ScreenerExchangeFilterChanged(_)
        | Message::ScreenerSortChanged(_)
        | Message::ScreenerContextsLoaded(_, _, _, _)
        | Message::ScreenerHistoryLoaded(_, _, _, _) => UpdateRoute::Screener,

        Message::OpenSettingsWindow
        | Message::OpenIntegrationsSettings
        | Message::HyperliquidProxyInputChanged(_)
        | Message::BuilderAddressChanged(_)
        | Message::BuilderFeeChanged(_)
        | Message::SaveBuilderCode
        | Message::SetBuilderCodeEnabled(_)
        | Message::CheckBuilderApproval
        | Message::ApproveBuilderInWallet
        | Message::BuilderApprovalChecked(_, _)
        | Message::BuilderWalletApprovalFinished(_, _)
        | Message::AddHyperliquidProxy
        | Message::RemoveHyperliquidProxy(_)
        | Message::SetHyperliquidProxiesEnabled(_)
        | Message::SettingsTabSelected(_)
        | Message::ThemeSettingsPageSelected(_)
        | Message::OpenUnlockCredentialsPopup
        | Message::DismissUnlockCredentialsPopup
        | Message::OpenCredentialStorageSettings
        | Message::SecretStorageSelectionChanged(_)
        | Message::EncryptedSecretPasswordChanged(_)
        | Message::EncryptedSecretConfirmChanged(_)
        | Message::UnlockEncryptedSecrets
        | Message::ApplySecretStorageSelection
        | Message::ClearConfigs
        | Message::ConfigsCleared(_) => UpdateRoute::Settings,

        Message::RefreshCalendar | Message::CalendarLoaded(_, _) | Message::Tick => {
            UpdateRoute::Calendar
        }

        Message::WindowMoved(_, _)
        | Message::WindowOpened(_)
        | Message::WindowClosed(_)
        | Message::WindowFocused(_)
        | Message::WindowResized(_, _)
        | Message::WindowDrag(_)
        | Message::WindowDragResize(_, _)
        | Message::WindowMinimize(_)
        | Message::WindowToggleMaximize(_)
        | Message::WindowClose(_) => UpdateRoute::Window,

        Message::ToggleChartScreenshotMenu(_, _)
        | Message::ToggleChartScreenshotObscurePositionEntry(_)
        | Message::ToggleChartScreenshotHidePositionsAndOrders(_)
        | Message::OpenChartScreenshot(_, _)
        | Message::ChartScreenshotCaptured(_, _, _)
        | Message::CopyChartScreenshot
        | Message::ChartScreenshotCopied(_)
        | Message::SaveChartScreenshot
        | Message::ChartScreenshotSaved(_)
        | Message::CloseChartScreenshotWindow => UpdateRoute::ChartScreenshot,

        Message::JournalFillsLoaded { .. }
        | Message::JournalClearCache
        | Message::JournalEditStart(_, _)
        | Message::JournalEditCancel(_)
        | Message::JournalEditSave(_)
        | Message::JournalBufferChanged(_, _, _)
        | Message::JournalCauseOfErrorChanged(_, _)
        | Message::JournalTagsChanged(_, _)
        | Message::JournalSelectTrade(_)
        | Message::JournalDeselectTrade
        | Message::JournalSnapshotTimeframe(_, _)
        | Message::JournalSnapshotCoverageChanged(_)
        | Message::JournalFilterChanged(_)
        | Message::JournalSortChanged(_)
        | Message::JournalPortfolioWindowChanged(_)
        | Message::JournalChartRevealTick
        | Message::JournalToggleAllAssets
        | Message::JournalToggleAccountValueChart(_)
        | Message::JournalToggleIncludeFeesInPnl
        | Message::JournalSnapshotLoaded { .. }
        | Message::JournalRefresh => UpdateRoute::Journal,

        Message::AddComparisonChart
        | Message::AddPairRatioChart
        | Message::AddVolatilityChart
        | Message::VolatilityWindowChanged(..)
        | Message::SpaghettiReload(_)
        | Message::SpaghettiSwitchTimeframe(_, _)
        | Message::SpaghettiFetchRequested(_)
        | Message::SpaghettiCandlesLoaded(_, _)
        | Message::SpaghettiWsCandleUpdate(_, _)
        | Message::SpaghettiWsCandleUnavailable(_, _)
        | Message::SpaghettiWsCandleLagged(_, _)
        | Message::SpaghettiOpenEditor(_)
        | Message::SpaghettiCloseEditor(_)
        | Message::SpaghettiEditorSearchChanged(_, _)
        | Message::SpaghettiAddSymbol(_, _)
        | Message::SpaghettiRemoveSymbol(_, _)
        | Message::SpaghettiWatchlistPresetSelected(_, _)
        | Message::SpaghettiClearWatchlistPreset(_)
        | Message::SpaghettiSetSession(_, _)
        | Message::SpaghettiSetSessionGranularityAuto(_)
        | Message::SpaghettiResetView(_)
        | Message::ToggleSpaghettiStyleMenu(_)
        | Message::ToggleSpaghettiLabels(_)
        | Message::SpaghettiSetColorMode(_, _)
        | Message::PairSetCandleMode(_, _)
        | Message::OpenDetachedSpaghettiChart(_) => UpdateRoute::Spaghetti,

        Message::OpenWalletClustersWindow
        | Message::WalletClusterNameInputChanged(_)
        | Message::WalletClusterCreate
        | Message::WalletClusterSelected(_)
        | Message::WalletClusterRenamed(_, _)
        | Message::WalletClusterDeleted(_)
        | Message::WalletClusterAddMember(_)
        | Message::WalletClusterRemoveMember(_, _)
        | Message::WalletClusterMemberWeightChanged(_, _, _)
        | Message::WalletClusterRefresh
        | Message::WalletClusterMemberLoaded(_, _, _, _, _)
        | Message::WalletClusterWsUpdate(_, _)
        | Message::WalletClusterOrderPriceChanged(_)
        | Message::WalletClusterOrderQuantityChanged(_)
        | Message::WalletClusterToggleOrderDenomination
        | Message::WalletClusterSetOrderKind(_)
        | Message::WalletClusterToggleReduceOnly
        | Message::WalletClusterSetMidPrice
        | Message::WalletClusterSubmitOrder { .. }
        | Message::WalletClusterClosePosition { .. }
        | Message::WalletClusterOrderResult { .. }
        | Message::WalletClusterOrderStatusLoaded { .. } => UpdateRoute::WalletCluster,

        Message::OpenCombinedPortfolioWindow
        | Message::CombinedPortfolioAddressChanged(_)
        | Message::CombinedPortfolioLabelChanged(_)
        | Message::CombinedPortfolioAddWallet
        | Message::CombinedPortfolioRemoveWallet(_)
        | Message::CombinedPortfolioRefresh
        | Message::CombinedPortfolioCacheLoaded(_, _, _)
        | Message::CombinedPortfolioLoaded(_, _, _)
        | Message::CombinedPortfolioScopeChanged(_)
        | Message::CombinedPortfolioWindowChanged(_) => UpdateRoute::CombinedPortfolio,

        Message::RemoteWalletDatabaseUrlChanged(_)
        | Message::SaveRemoteWalletDatabase
        | Message::DisconnectRemoteWalletDatabase
        | Message::RemoteWalletDatabaseSync
        | Message::RemoteWalletDatabaseLoaded(_, _)
        | Message::OpenWalletTrackerWindow
        | Message::OpenWalletDetailsWindow(_)
        | Message::RefreshWalletDetails(_)
        | Message::CompactWalletSelected(_, _)
        | Message::CompactWalletBack(_)
        | Message::CompactWalletRefresh(_)
        | Message::CompactWalletDetailsLoaded(_, _, _, _)
        | Message::WalletDetailsLoaded(_, _, _, _)
        | Message::WalletDetailsWsUpdate(_, _)
        | Message::WalletTrackerInputChanged(_)
        | Message::WalletTrackerLabelInputChanged(_)
        | Message::WalletTrackerAdd
        | Message::WalletTrackerMute(_)
        | Message::WalletTrackerUnmute(_)
        | Message::WalletTrackerRemove(_)
        | Message::WalletTrackerLabelChanged(_, _)
        | Message::WalletTrackerRefresh
        | Message::WalletTrackerRefreshDue
        | Message::WalletTrackerRefreshOne(_)
        | Message::WalletTrackerRefreshOrdersDue
        | Message::WalletTrackerRefreshOrders(_)
        | Message::WalletTrackerLoaded(_, _, _)
        | Message::WalletTrackerBatchLoaded(_, _)
        | Message::WalletTrackerOrdersLoaded(_, _, _) => UpdateRoute::WalletTracker,

        Message::RefreshPortfolio
        | Message::PortfolioLoaded(_, _, _)
        | Message::RefreshIncome
        | Message::IncomeLoaded(_, _, _)
        | Message::SetIncomePaneView(_)
        | Message::SetPortfolioPnlValueMode(_)
        | Message::SetPortfolioScope(_)
        | Message::SetPortfolioWindow(_) => UpdateRoute::PortfolioIncome,

        Message::ToggleDrawingMenu(_, _, _)
        | Message::SetDrawingTool(_, _, _)
        | Message::AddAnnotation(_, _)
        | Message::RemoveAnnotation(_, _)
        | Message::UpdateAnnotation(_, _)
        | Message::SelectAnnotation(_, _)
        | Message::RestyleAnnotation(_, _, _)
        | Message::ClearDrawingTool(_, _) => UpdateRoute::Annotations,

        Message::ChartFocused(_)
        | Message::ChartReload(_)
        | Message::ChartResetView(_, _)
        | Message::ChartSwitchTimeframe(_, _)
        | Message::AllChartsSwitchTimeframe(_)
        | Message::ToggleMacroMenu(_)
        | Message::ChartEmaCloudAdded(_)
        | Message::ChartEmaCloudRemoved(_, _)
        | Message::ChartEmaCloudToggled(_, _)
        | Message::ChartEmaCloudPeriodChanged(_, _, _, _)
        | Message::ChartEmaCloudTimeframeChanged(_, _, _)
        | Message::ChartEmaCloudColorChanged(_, _, _)
        | Message::ChartEmaCloudOpacityChanged(_, _, _)
        | Message::ToggleMacroIndicator(_, _)
        | Message::ChartMovingAveragePeriodChanged(_, _, _)
        | Message::OpenQuickTradeEditor(_)
        | Message::QuickTradeActionAdded
        | Message::QuickTradeActionSideToggled(_)
        | Message::QuickTradeActionDenominationToggled(_)
        | Message::QuickTradeActionQuantityChanged(_, _)
        | Message::QuickTradeActionRemoved(_)
        | Message::SaveQuickTradeActions
        | Message::CloseQuickTradeEditor
        | Message::ToggleChartEarningsMarkers(_)
        | Message::ChartEarningsEventsLoaded(_, _, _)
        | Message::ChartEarningsFilingSummaryLoaded(_, _, _)
        | Message::OpenChartEarningsFiling(_, _, _)
        | Message::ChartEarningsFilingOpenResult(_)
        | Message::MacroCandlesCached(_, _)
        | Message::MacroCandlesLoaded(_, _)
        | Message::ChartCachedCandlesLoaded(_, _, _)
        | Message::ChartCandlesLoaded(_, _)
        | Message::ChartPriceChangeHistoryLoaded(_, _)
        | Message::ChartOpenInterestCapsLoaded(_, _)
        | Message::ChartOpenInterestCapStatusLoaded(_, _)
        | Message::ChartOpenInterestCapStream(_)
        | Message::ChartSecondaryCandlesLoaded(_, _)
        | Message::ChartFundingHistoryLoaded(_, _)
        | Message::ChartWsCandleUpdate(_, _, _, _, _)
        | Message::ChartWsCandleUnavailable(_, _, _, _, _)
        | Message::ChartWsCandleLagged(_, _, _, _, _)
        | Message::ChartPriceFlashTick
        | Message::ChartHudOrderAnimationTick
        | Message::ChartHudArmToggled(_, _)
        | Message::ChartHudControlChanged(_, _, _, _)
        | Message::ChartHudSafetyTick
        | Message::ChartHoverStateChanged(_, _, _, _, _)
        | Message::ChartOrderCancelHoverAnimationTick
        | Message::ChartEarningsMarkerHoverAnimationTick
        | Message::ChartWsAssetCtxUpdate(_, _, _, _)
        | Message::ChartWsAssetCtxLagged(_, _, _, _)
        | Message::ChartAssetContextRestFetched(_, _, _)
        | Message::ChartSpotAssetContextsRestFetched(_, _)
        | Message::ChartViewportChanged(_, _, _)
        | Message::ChartFundingPanelHeightChanged(_, _, _)
        | Message::ChartSessionPanelHeightChanged(_, _, _)
        | Message::ToggleFundingRateDisplayMode(_)
        | Message::FundingRefreshTick
        | Message::ToggleOpenInterestNotional(_)
        | Message::ToggleAssetVolumeNotional(_)
        | Message::ToggleOutcomeVolumeNotional(_)
        | Message::ChartSymbolSelected(_, _)
        | Message::ChartSecondarySymbolSelected(_, _)
        | Message::ChartSecondarySymbolRemoved(_)
        | Message::ToggleChartInvert(_)
        | Message::ToggleChartTradeMarkers(_)
        | Message::ToggleChartHeaderCollapsed(_)
        | Message::ChartOpenEditor(_)
        | Message::ChartCloseEditor(_)
        | Message::ChartEditorSearchChanged(_, _)
        | Message::ChartEditorSubmit(_)
        | Message::ChartSecondaryOpenEditor(_)
        | Message::ChartSecondaryCloseEditor(_)
        | Message::ChartSecondaryEditorSearchChanged(_, _)
        | Message::ChartSecondaryEditorSubmit(_)
        | Message::OpenDetachedChart(_)
        | Message::OpenDetachedChartForSymbol(_)
        | Message::AddChart(_, _) => UpdateRoute::Chart,

        Message::PositionsSortChanged(_)
        | Message::ToggleHiddenPosition(_)
        | Message::ToggleShowHiddenPositions
        | Message::OpenPnlCard(_)
        | Message::SetPnlCardDisplayMode(_, _)
        | Message::SetPnlCardPercentMode(_, _)
        | Message::TogglePnlCardPricePrivacy(_, _)
        | Message::TogglePnlCardPositionSize(_, _)
        | Message::CopyPnlCard(_)
        | Message::PnlCardCopied(_)
        | Message::SavePnlCard(_)
        | Message::PnlCardSaved(_)
        | Message::ToggleAccountPicker
        | Message::AccountPickerSelected(_)
        | Message::AccountPickerRenameToggled(_)
        | Message::AccountPickerLabelChanged(_, _)
        | Message::OpenAddAccountWindow
        | Message::DiscoverAccountSubaccounts(_)
        | Message::AddAccountNameChanged(_)
        | Message::AddAccountAddressChanged(_)
        | Message::AddAccountDiscoverSubaccounts
        | Message::AddAccountSubaccountsLoaded(_, _)
        | Message::AddAccountTargetSelected(_)
        | Message::AddAccountKeyChanged(_)
        | Message::AddAccountSwitchToggled(_)
        | Message::AddAccountSubmit
        | Message::AddAccountCancel
        | Message::GhostWallet(_)
        | Message::ForgetGhostAccount(_)
        | Message::DeleteSavedAccount(_)
        | Message::ConnectWallet
        | Message::DisconnectWallet
        | Message::AccountDataLoaded(_, _, _)
        | Message::RetryTwapReconciliationAccountData(_)
        | Message::RefreshTransferHistory
        | Message::TransferHistoryLoaded(_, _, _, _)
        | Message::TransferHistoryPage(_, _)
        | Message::ToggleTransferDetails(_, _)
        | Message::RefreshAccountData
        | Message::AccountRefreshBackoffElapsed(_)
        | Message::AllMidsBootstrapLoaded(_, _)
        | Message::PositionPnlWsBookUpdate { .. }
        | Message::PositionClosePreviewHovered(_, _)
        | Message::PositionCloseBook { .. }
        | Message::PositionCloseFeeLoaded { .. }
        | Message::PositionPnlWsBookLagged { .. }
        | Message::WsUserDataUpdate(_, _) => UpdateRoute::Account,

        Message::HydromancerKeyInputChanged(_)
        | Message::SaveHydromancerKey
        | Message::ReconnectLiquidations
        | Message::ReconnectTrackedTrades
        | Message::WsHydromancerLiquidation { .. }
        | Message::WsHydromancerTrackedTrades { .. }
        | Message::ClearLiquidations
        | Message::LiquidationFeedScrolled(_)
        | Message::ClearTrackedTrades
        | Message::RefreshTelegramFeed
        | Message::TelegramFeedRefreshTick
        | Message::TelegramFeedLoaded(_, _, _)
        | Message::TelegramAvatarLoaded(_, _, _, _)
        | Message::TelegramMediaLoaded(_, _, _, _, _)
        | Message::ToggleTelegramFastFeed
        | Message::TelegramFeedDismissOnboarding
        | Message::TelegramFeedShowOnboarding
        | Message::ToggleTelegramFastAdvanced
        | Message::TelegramFastCountryCodeChanged(_)
        | Message::TelegramFastEditNumber
        | Message::TelegramFastApiIdChanged(_)
        | Message::TelegramFastApiHashChanged(_)
        | Message::TelegramFastPhoneChanged(_)
        | Message::TelegramFastCodeChanged(_)
        | Message::TelegramFastPasswordChanged(_)
        | Message::TelegramFastRequestCode
        | Message::TelegramFastSubmitCode
        | Message::TelegramFastSubmitPassword
        | Message::TelegramFastSignOut
        | Message::TelegramFastAuthResult(_, _)
        | Message::TelegramFastFeedEvent(_, _)
        | Message::TelegramFeedChannelInputChanged(_)
        | Message::TelegramFeedAddChannel
        | Message::TelegramPrivateChannelsRefresh
        | Message::TelegramPrivateChannelsLoaded(_, _)
        | Message::TelegramFeedAddPrivateChannel(_)
        | Message::ToggleTelegramPrivateChannelCandidatesExpanded
        | Message::TelegramFeedRemoveChannel(_)
        | Message::ToggleTelegramFeedChannelsExpanded
        | Message::ToggleTelegramFeedNotifications
        | Message::ToggleTelegramFeedOutcomeMarkets
        | Message::XFeedAccessTokenChanged(_)
        | Message::XFeedOAuthClientIdChanged(_)
        | Message::XFeedRefreshTokenChanged(_)
        | Message::XFeedConnect
        | Message::XAccessTokenRefreshed(_, _)
        | Message::XFeedAuthLoaded(_, _)
        | Message::XFeedClearAccessToken
        | Message::XFeedListsRefresh
        | Message::XFeedListsLoaded(_, _)
        | Message::XFeedSourceSelected(_, _)
        | Message::RefreshXFeed(_)
        | Message::XFeedRefreshTick
        | Message::XFeedLoaded(_, _, _)
        | Message::XProfileImageLoaded(_, _) => UpdateRoute::Feed,

        Message::HyperdashKeyInputChanged(_)
        | Message::SaveHyperdashKey
        | Message::ToggleLiquidationOverlay(_)
        | Message::ChartLiquidationLoaded(_, _, _)
        | Message::RefreshLiquidations
        | Message::LiquidationsDistributionLoaded(_, _, _)
        | Message::RefreshLiquidationsDistribution
        | Message::LiquidationsDistributionSearchChanged(_)
        | Message::ToggleLiquidationsDistributionSymbolPicker
        | Message::LiquidationsDistributionSymbolSelected(_)
        | Message::LiquidationsDistributionZoomed { .. }
        | Message::ResetLiquidationsDistributionZoom
        | Message::ToggleHeatmapOverlay(_)
        | Message::ChartHeatmapLoaded(_, _, _)
        | Message::RefreshHeatmap => UpdateRoute::Hyperdash,

        Message::OpenRouterKeyInputChanged(_)
        | Message::SaveOpenRouterKey
        | Message::OpenRouterKeyChecked(_, _)
        | Message::OpenRouterModelChanged(_) => UpdateRoute::OpenRouter,
    }
}

#[cfg(test)]
mod tests;
