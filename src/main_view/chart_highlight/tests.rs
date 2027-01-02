use super::*;
use crate::canvas_state::WorkspaceId;
use crate::chart_state::ChartInstance;
use crate::config::KeroseneConfig;
use crate::timeframe::Timeframe;
use iced::advanced::renderer::Headless;
use iced::advanced::{Layout, Shell, clipboard, layout, renderer, widget::Tree};
use iced::{Font, Pixels, Size};

fn two_charts() -> (TradingTerminal, pane_grid::Pane) {
    let (mut terminal, _) = TradingTerminal::boot_from_config(KeroseneConfig {
        active_symbol: "BTC".into(),
        active_symbol_highlight_enabled: true,
        outer_widget_border_enabled: false,
        pane_dividers_enabled: false,
        pane_corner_radius: 8.0,
        ..KeroseneConfig::default()
    });
    let (mut panes, left) = pane_grid::State::new(PaneKind::Chart(1));
    let (right, _) = panes
        .split(pane_grid::Axis::Vertical, left, PaneKind::Chart(2))
        .expect("split test grid");
    terminal.panes = panes;
    terminal.charts.clear();
    for (id, symbol) in [(1, "BTC"), (2, "ETH")] {
        terminal
            .charts
            .insert(id, ChartInstance::new(id, symbol.into(), Timeframe::H1));
    }
    (terminal, right)
}

fn grid(terminal: &TradingTerminal) -> ChartHighlights<'_> {
    ChartHighlights::new(
        terminal,
        ChartHighlightSurface::Grid {
            panes: &terminal.panes,
            dragging: None,
        },
    )
}

#[test]
fn matches_primary_market_keys_across_timeframes_and_windows() {
    let (mut terminal, _) = two_charts();
    terminal.primary_chart_id = Some(2);
    let mut other = ChartInstance::new(2, "dex:BTC".into(), Timeframe::M1);
    other.set_secondary_symbol_identity("BTC".into(), "BTC".into());
    terminal.charts.insert(2, other);

    let active = |terminal: &TradingTerminal, id| {
        ChartHighlights::new(terminal, ChartHighlightSurface::Detached(id)).charts[0].active
    };
    assert!(active(&terminal, 1));
    assert!(!active(&terminal, 2));
    terminal
        .charts
        .insert(2, ChartInstance::new(2, "BTC".into(), Timeframe::M1));
    assert!(grid(&terminal).charts.iter().all(|target| target.active));
    terminal.muted_tickers.insert("BTC".into());
    assert!(!active(&terminal, 1));
    terminal.active_symbol.clear();
    terminal.charts.insert(2, ChartInstance::new_empty(2));
    assert!(!active(&terminal, 2));
}

#[test]
fn switches_reverse_in_place_and_stop_requesting_frames() {
    let (mut terminal, right) = two_charts();
    let mut state = HighlightState::default();
    let start = Instant::now();
    assert!(state.advance(&grid(&terminal), start));
    let switch = start + SWEEP_DURATION;
    assert!(!state.advance(&grid(&terminal), switch));
    let _ = terminal.update(Message::PaneClicked(WorkspaceId::Main, right));
    assert_eq!(terminal.active_symbol, "ETH");
    assert!(state.advance(&grid(&terminal), switch));

    let mid = switch + SWEEP_DURATION / 2;
    assert!(state.advance(&grid(&terminal), mid));
    let progress =
        |state: &HighlightState, id, now| state.sweeps[&id].interpolate(0.0_f32, 1.0, now);
    let old = progress(&state, 1, mid);
    let new = progress(&state, 2, mid);
    assert!(0.0 < old && old < 0.5);
    assert!(0.5 < new && new < 1.0);

    terminal.apply_active_symbol_selection("BTC".into(), "BTC".into());
    assert!(state.advance(&grid(&terminal), mid));
    assert_eq!(progress(&state, 1, mid), old);
    assert_eq!(progress(&state, 2, mid), new);
    assert!(!state.advance(&grid(&terminal), mid + SWEEP_DURATION));
    assert_eq!(state.sweeps.len(), 1);
    assert!(state.sweeps.contains_key(&1));

    terminal.apply_active_symbol_selection("SOL".into(), "SOL".into());
    terminal
        .charts
        .get_mut(&1)
        .expect("left chart")
        .set_symbol_identity("SOL".into(), "SOL".into());
    assert!(state.advance(&grid(&terminal), mid + SWEEP_DURATION));
}

#[tokio::test]
async fn pane_outline_traces_the_perimeter_and_leaves_clicks_to_the_grid() {
    let (terminal, right) = two_charts();
    let mut renderer = Renderer::new(Font::DEFAULT, Pixels(12.0), Some("tiny-skia"))
        .await
        .expect("software renderer");
    // Place the grid below and to the right of the window origin, like the app shell.
    let mut view: Element<'_, Message> = iced::widget::container(terminal.view_main_pane_grid())
        .padding([18, 12])
        .into();
    let size = Size::new(1200.0, 480.0);
    let bounds = Rectangle::with_size(size);
    let mut tree = Tree::new(view.as_widget());
    let node = view
        .as_widget_mut()
        .layout(&mut tree, &renderer, &layout::Limits::new(size, size));
    let theme = Theme::Dark;
    let start = Instant::now();
    let mut render = |elapsed| {
        view.as_widget_mut().update(
            &mut tree,
            &Event::Window(window::Event::RedrawRequested(start + elapsed)),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &renderer,
            &mut clipboard::Null,
            &mut Shell::new(&mut Vec::new()),
            &bounds,
        );
        iced::advanced::Renderer::reset(&mut renderer, bounds);
        view.as_widget().draw(
            &tree,
            &mut renderer,
            &theme,
            &renderer::Style::default(),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &bounds,
        );
        renderer.screenshot(Size::new(1200, 480), 1.0, theme.palette().background)
    };
    let before = render(Duration::ZERO);
    let partial = render(SWEEP_DURATION / 4);
    let full = render(SWEEP_DURATION);
    let pixel = |image: &[u8], x: usize, y: usize| {
        let start = 4 * (1200 * y + x);
        [image[start], image[start + 1], image[start + 2]]
    };
    let change = |image: &[u8], x, y| {
        pixel(&before, x, y)
            .into_iter()
            .zip(pixel(image, x, y))
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .expect("RGB channels")
    };
    // The top edge appears before the left edge. Distinguish the strong
    // two-pixel border from the subtle tint already present inside the pane.
    assert!(change(&partial, 300, 18) > 20);
    assert!(change(&partial, 12, 240) < 20);
    assert!(change(&full, 12, 240) > 20);
    assert!(change(&full, 13, 240) > 20);
    assert!(change(&full, 300, 461) > 20);
    assert!((1..20).contains(&change(&full, 300, 240)));
    assert_eq!(change(&full, 900, 18), 0);
    assert_eq!(change(&full, 300, 17), 0);
    let mut messages = Vec::new();
    view.as_widget_mut().update(
        &mut tree,
        &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Layout::new(&node),
        mouse::Cursor::Available(Point::new(900.0, 240.0)),
        &renderer,
        &mut clipboard::Null,
        &mut Shell::new(&mut messages),
        &bounds,
    );
    assert!(messages.iter().any(|message| matches!(message,
        Message::PaneClicked(WorkspaceId::Main, pane) if *pane == right)));
}
