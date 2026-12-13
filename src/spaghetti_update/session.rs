use crate::app_state::TradingTerminal;
use crate::chart_state::ChartBackfillFetchContext;
use crate::message::Message;
use crate::spaghetti;
use crate::spaghetti_state::SpaghettiChartId;

use iced::Task;

impl TradingTerminal {
    pub(crate) fn expire_spaghetti_sessions(&mut self, now_ms: u64) -> Task<Message> {
        let expired: Vec<_> = self
            .spaghetti_charts
            .iter()
            .filter_map(|(&id, inst)| {
                let session = inst.canvas.active_session?;
                (!session.is_available(now_ms)).then_some(id)
            })
            .collect();
        Task::batch(
            expired
                .into_iter()
                .map(|id| self.set_spaghetti_session(id, None)),
        )
    }

    pub(super) fn set_spaghetti_session(
        &mut self,
        id: SpaghettiChartId,
        session: Option<spaghetti::Session>,
    ) -> Task<Message> {
        let now_ms = Self::now_ms();
        if session.is_some_and(|s| !s.is_available(now_ms)) {
            return Task::none();
        }
        let chart_backfill_source = self.chart_backfill_source;
        let read_data_provider_generation = self.read_data_provider_generation;
        let hydromancer_generation = self.hydromancer_key_generation;
        let hydromancer_api_key = self.hydromancer_api_key_for_task();
        let instance_epoch = self.spaghetti_instance_epoch;
        if let Some(inst) = self.spaghetti_charts.get_mut(&id) {
            if inst.canvas.volatility.is_some() {
                return Task::none();
            }
            inst.canvas.active_session = session;
            Self::normalize_spaghetti_session(inst, now_ms);
            inst.canvas.reset_epoch = inst.canvas.reset_epoch.saturating_add(1);
            inst.canvas.cache.clear();

            let mut tasks = Vec::new();
            inst.health.clear();
            for series in &mut inst.canvas.series {
                series.candles.clear();
                series.loaded = false;
                tasks.push(Self::fetch_spaghetti_candles(
                    id,
                    instance_epoch,
                    &series.symbol,
                    inst.interval,
                    inst.canvas.active_session,
                    inst.session_granularity,
                    ChartBackfillFetchContext::new(
                        chart_backfill_source,
                        read_data_provider_generation,
                        hydromancer_generation,
                        hydromancer_api_key.clone(),
                    ),
                ));
            }
            self.persist_config();
            if !tasks.is_empty() {
                return Task::batch(tasks);
            }
        }
        Task::none()
    }

    pub(super) fn set_spaghetti_session_granularity_auto(
        &mut self,
        id: SpaghettiChartId,
    ) -> Task<Message> {
        let chart_backfill_source = self.chart_backfill_source;
        let read_data_provider_generation = self.read_data_provider_generation;
        let hydromancer_generation = self.hydromancer_key_generation;
        let hydromancer_api_key = self.hydromancer_api_key_for_task();
        let instance_epoch = self.spaghetti_instance_epoch;
        if let Some(inst) = self.spaghetti_charts.get_mut(&id) {
            if inst.session_granularity.is_none() {
                return Task::none();
            }
            inst.session_granularity = None;

            if inst.canvas.active_session.is_none() {
                self.persist_config();
                return Task::none();
            }

            let mut tasks = Vec::new();
            inst.health.clear();
            for series in &mut inst.canvas.series {
                series.candles.clear();
                series.loaded = false;
                tasks.push(Self::fetch_spaghetti_candles(
                    id,
                    instance_epoch,
                    &series.symbol,
                    inst.interval,
                    inst.canvas.active_session,
                    inst.session_granularity,
                    ChartBackfillFetchContext::new(
                        chart_backfill_source,
                        read_data_provider_generation,
                        hydromancer_generation,
                        hydromancer_api_key.clone(),
                    ),
                ));
            }
            Self::refresh_spaghetti_session_anchor(inst);
            inst.canvas.reset_epoch = inst.canvas.reset_epoch.saturating_add(1);
            inst.canvas.cache.clear();
            self.persist_config();
            if !tasks.is_empty() {
                return Task::batch(tasks);
            }
        }
        Task::none()
    }

    pub(super) fn reset_spaghetti_view(&mut self, id: SpaghettiChartId) -> Task<Message> {
        if let Some(inst) = self.spaghetti_charts.get_mut(&id) {
            inst.canvas.reset_epoch = inst.canvas.reset_epoch.saturating_add(1);
            inst.canvas.cache.clear();
        }
        Task::none()
    }
}
