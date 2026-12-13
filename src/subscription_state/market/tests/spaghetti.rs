use super::*;

#[test]
fn spaghetti_market_streams_include_unloaded_series_but_skip_empty_or_hidden_symbols() {
    let mut terminal = TradingTerminal::boot().0;
    terminal.spaghetti_charts.clear();
    terminal.muted_tickers.insert("HIDDEN".to_string());

    let mut instance = SpaghettiChartInstance::new_empty(7);
    instance.canvas = SpaghettiCanvas::new();
    instance.canvas.series = vec![
        spaghetti_series("BTC", true),
        spaghetti_series("ETH", true),
        spaghetti_series("SOL", false),
        spaghetti_series("", true),
        spaghetti_series("HIDDEN", true),
    ];
    terminal.spaghetti_charts.insert(7, instance);

    let mut subscriptions = Vec::new();
    terminal.push_spaghetti_market_subscriptions(&mut subscriptions);

    assert_eq!(subscriptions.len(), 3);
}

#[test]
fn volatility_uses_only_daily_history_without_a_live_stream() {
    let mut terminal = TradingTerminal::boot().0;
    terminal.spaghetti_charts.clear();
    let mut instance = SpaghettiChartInstance::new_volatility(7);
    instance.canvas.series.push(spaghetti_series("BTC", false));
    terminal.spaghetti_charts.insert(7, instance);
    let mut subscriptions = Vec::new();
    terminal.push_spaghetti_market_subscriptions(&mut subscriptions);
    assert!(subscriptions.is_empty());
}
