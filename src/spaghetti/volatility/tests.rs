use super::*;
use crate::helpers::assert_close_tight;

fn close(day: u64, price: f64) -> Candle {
    Candle::test_ohlcv(day * DAY_MS, (day + 1) * DAY_MS - 1, [price; 4], 10.0)
}

#[test]
fn rolling_windows_use_annualized_squared_log_returns_and_roll_off_moves() {
    for window in VolatilityWindow::ALL {
        let n = window.days() as u64;
        let mut prices = vec![close(1, 50.0)];
        prices.extend((2..=n + 2).map(|day| close(day, 100.0)));
        assert!(realized_volatility(&prices[..n as usize], window).is_empty());
        let result = realized_volatility(&prices, window);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, (n + 1) * DAY_MS);
        assert_close_tight(result[0].1, 100.0 * 2_f64.ln() * (365.0 / n as f64).sqrt());
        assert_eq!(result[1], ((n + 2) * DAY_MS, 0.0));
    }
}

#[test]
fn missing_or_invalid_closes_interrupt_the_line_until_a_complete_window_returns() {
    let mut prices = (1..=17).map(|day| close(day, 100.0)).collect::<Vec<_>>();
    let expected = [(8 * DAY_MS, 0.0), (17 * DAY_MS, 0.0)];
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        prices[8].close = bad;
        assert_eq!(
            realized_volatility(&prices, VolatilityWindow::Days7),
            expected
        );
    }
    prices[8] = close(9, 100.0);
    prices[8].volume = 0.0;
    assert_eq!(
        realized_volatility(&prices, VolatilityWindow::Days7),
        expected
    );
    prices.remove(8);
    assert_eq!(
        realized_volatility(&prices, VolatilityWindow::Days7),
        expected
    );
}

#[test]
fn refresh_waits_for_a_new_utc_day_and_handles_sleep() {
    assert!(!Volatility::refresh_due(DAY_MS, DAY_MS * 2 + 9_999));
    assert!(Volatility::refresh_due(DAY_MS, DAY_MS * 2 + 10_000));
    assert!(!Volatility::refresh_due(DAY_MS * 2, DAY_MS * 2 + 10_000));
    assert!(Volatility::refresh_due(DAY_MS, DAY_MS * 6));
}
