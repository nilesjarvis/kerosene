use super::{MARKET_CLOCK_SESSIONS, MarketClockState, MarketSession};
use crate::app_time::utc_datetime_from_unix_ms;

const MINUTE_MS: u64 = 60_000;
// Allow a delayed status tick without replaying stale reminders after sleep.
const ALERT_GRACE_MS: u64 = 10_000;

pub(crate) struct MarketSessionAlerts {
    pub(crate) enabled: bool,
    checked_minute: u64,
}

impl MarketSessionAlerts {
    pub(crate) fn new(enabled: bool, now_ms: u64) -> Self {
        Self {
            enabled,
            checked_minute: now_ms / MINUTE_MS,
        }
    }

    /// Exchange bells fall on whole minutes. Check each minute once, even
    /// across repeated ticks, toggles, or a backward wall-clock adjustment.
    pub(crate) fn take_due(&mut self, now_ms: u64) -> Vec<String> {
        let minute = now_ms / MINUTE_MS;
        if minute <= self.checked_minute {
            return Vec::new();
        }
        self.checked_minute = minute;
        if !self.enabled || now_ms % MINUTE_MS >= ALERT_GRACE_MS {
            return Vec::new();
        }

        let now = utc_datetime_from_unix_ms(minute * MINUTE_MS);
        MARKET_CLOCK_SESSIONS
            .into_iter()
            .filter_map(|session| {
                let (action, bell) = match session.clock_at(now).state {
                    MarketClockState::Open { close } => ("closes", close),
                    MarketClockState::Closed {
                        next_open: Some(open),
                        ..
                    } => ("opens", open),
                    _ => return None,
                };
                let lead = match bell.signed_duration_since(now).num_minutes() {
                    5 => "5 minutes",
                    1 => "1 minute",
                    _ => return None,
                };
                let market = match session {
                    MarketSession::Asia => "Tokyo",
                    _ => session.label(),
                };
                Some(format!(
                    "{market} {action} in {lead} ({})",
                    bell.format("%H:%M %Z")
                ))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
