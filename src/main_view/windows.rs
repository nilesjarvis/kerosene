use super::chart_highlight::ChartHighlightSurface;
use crate::app_state::TradingTerminal;
use crate::chart_state::ChartSurfaceId;
use crate::message::Message;
use iced::{Element, Theme, window};

// ---------------------------------------------------------------------------
// Window Routing
// ---------------------------------------------------------------------------

impl TradingTerminal {
    pub(crate) fn view_window(&self, window_id: window::Id) -> Element<'_, Message> {
        if Some(window_id) == self.main_window_id {
            return self.view_main_window(window_id);
        }

        let content = if self
            .book_inspector
            .as_ref()
            .is_some_and(|state| state.window_id == window_id)
        {
            self.view_book_inspector()
        } else if Some(window_id) == self.wallet_tracker.window_id {
            self.view_wallet_tracker()
        } else if Some(window_id) == self.combined_portfolio.window_id {
            self.view_combined_portfolio()
        } else if Some(window_id) == self.console.window_id {
            self.view_console()
        } else if Some(window_id) == self.agent.window_id {
            self.view_agent_window()
        } else if Some(window_id) == self.wallet_clusters.window_id {
            self.view_wallet_clusters()
        } else if self.wallet_detail_windows.contains_key(&window_id) {
            self.view_wallet_details(window_id)
        } else if self
            .twap_orders
            .values()
            .any(|twap| twap.window_id == Some(window_id))
        {
            self.view_twap_details(window_id)
        } else if self.advanced_order_history_windows.contains_key(&window_id) {
            self.view_advanced_order_history_details(window_id)
        } else if Some(window_id) == self.journal.window_id {
            self.view_journal()
        } else if Some(window_id) == self.settings_window_id {
            self.view_settings()
        } else if self
            .add_account_window
            .as_ref()
            .is_some_and(|state| state.window_id == window_id)
        {
            self.view_add_account_window()
        } else if Some(window_id) == self.screener.window_id {
            self.view_screener_window()
        } else if Some(window_id) == self.chart_screenshot_window_id {
            self.view_chart_screenshot_window()
        } else if self.pnl_card_windows.contains_key(&window_id) {
            self.view_pnl_card_window(window_id)
        } else if self
            .quick_trade_editor
            .as_ref()
            .is_some_and(|state| state.window_id == window_id)
        {
            self.view_quick_trade_editor_window()
        } else if let Some(state) = self.detached_chart_windows.get(&window_id) {
            self.view_with_chart_highlights(
                self.view_detached_chart_window(
                    state.chart_id,
                    ChartSurfaceId::Detached(window_id),
                ),
                ChartHighlightSurface::Detached(state.chart_id),
            )
        } else if let Some(state) = self.detached_spaghetti_windows.get(&window_id) {
            self.view_detached_spaghetti_window(state.chart_id)
        } else if let Some(canvas_id) = self
            .canvases
            .iter()
            .find_map(|(id, canvas)| (canvas.window_id == Some(window_id)).then_some(*id))
        {
            self.view_canvas(canvas_id)
        } else {
            self.view_main()
        };

        self.view_window_chrome(window_id, content)
    }

    pub(crate) fn window_title(&self, window_id: window::Id) -> String {
        if let Some(state) = self
            .book_inspector
            .as_ref()
            .filter(|state| state.window_id == window_id)
        {
            return format!(
                "Kerosene Orders — {}",
                self.display_name_for_symbol(&state.coin)
            );
        }
        if Some(window_id) == self.wallet_tracker.window_id {
            "Kerosene Wallet Tracker".to_string()
        } else if Some(window_id) == self.combined_portfolio.window_id {
            "Kerosene Combined Portfolio".to_string()
        } else if Some(window_id) == self.console.window_id {
            "Kerosene Console".to_string()
        } else if Some(window_id) == self.agent.window_id {
            "Kerosene Assistant".to_string()
        } else if Some(window_id) == self.wallet_clusters.window_id {
            "Kerosene Wallet Clusters".to_string()
        } else if let Some(state) = self.wallet_detail_windows.get(&window_id) {
            let display = self.wallet_display(&state.address);
            format!("Kerosene Wallet Details - {}", display.primary)
        } else if let Some(twap) = self
            .twap_orders
            .values()
            .find(|twap| twap.window_id == Some(window_id))
        {
            format!("Kerosene TWAP #{} - {}", twap.id, twap.display_coin)
        } else if let Some(entry_id) = self.advanced_order_history_windows.get(&window_id) {
            self.advanced_order_history
                .iter()
                .find(|entry| entry.id == *entry_id)
                .map(|entry| {
                    format!(
                        "Kerosene {} History - {}",
                        entry.kind.label(),
                        entry.display_coin
                    )
                })
                .unwrap_or_else(|| "Kerosene Advanced Order History".to_string())
        } else if Some(window_id) == self.journal.window_id {
            "Kerosene Trading Journal".to_string()
        } else if Some(window_id) == self.settings_window_id {
            "Kerosene Settings".to_string()
        } else if self
            .add_account_window
            .as_ref()
            .is_some_and(|state| state.window_id == window_id)
        {
            "Kerosene Add Account".to_string()
        } else if Some(window_id) == self.screener.window_id {
            "Kerosene Screener".to_string()
        } else if Some(window_id) == self.chart_screenshot_window_id {
            "Kerosene Chart Screenshot".to_string()
        } else if let Some(state) = self.pnl_card_windows.get(&window_id) {
            match &state.target {
                crate::pnl_card::PnlCardTarget::Position(coin) => {
                    format!("Kerosene PnL Card - {}", self.display_name_for_symbol(coin))
                }
                crate::pnl_card::PnlCardTarget::Summary => {
                    "Kerosene PnL Card - Summary".to_string()
                }
            }
        } else if self
            .quick_trade_editor
            .as_ref()
            .is_some_and(|state| state.window_id == window_id)
        {
            "Kerosene Quick Trade Actions".to_string()
        } else if let Some(state) = self.detached_chart_windows.get(&window_id) {
            self.charts
                .get(&state.chart_id)
                .map(|instance| {
                    format!(
                        "Kerosene Chart - {} {}",
                        instance.symbol_display,
                        instance.interval.label()
                    )
                })
                .unwrap_or_else(|| "Kerosene Chart".to_string())
        } else if let Some(state) = self.detached_spaghetti_windows.get(&window_id) {
            self.detached_spaghetti_window_title(state.chart_id)
        } else if let Some(canvas) = self
            .canvases
            .values()
            .find(|canvas| canvas.window_id == Some(window_id))
        {
            format!("Kerosene {}", canvas.label)
        } else {
            "Kerosene Trading Terminal".to_string()
        }
    }

    pub(crate) fn window_theme(state: &Self, _window_id: window::Id) -> Theme {
        state.theme()
    }

    pub(crate) fn window_scale_factor(state: &Self, _window_id: window::Id) -> f32 {
        state.ui_scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pnl_card::{
        PnlCardDisplayMode, PnlCardPercentMode, PnlCardTarget, PnlCardWindowState,
    };

    #[test]
    fn pnl_card_window_title_resolves_outcome_coin_label() {
        let (mut terminal, _) = TradingTerminal::boot();
        terminal
            .outcome_display_labels
            .insert("#950".to_string(), "YES: Will BTC close green?".to_string());
        let window_id = window::Id::unique();
        terminal.pnl_card_windows.insert(
            window_id,
            PnlCardWindowState {
                target: PnlCardTarget::Position("#950".to_string()),
                account_address: String::new(),
                display_mode: PnlCardDisplayMode::Both,
                percent_mode: PnlCardPercentMode::Leveraged,
                obscure_prices: false,
                show_position_size: false,
            },
        );

        assert_eq!(
            terminal.window_title(window_id),
            "Kerosene PnL Card - YES: Will BTC close green?"
        );
    }
}
