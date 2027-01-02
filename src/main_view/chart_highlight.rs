use crate::app_state::TradingTerminal;
use crate::chart_state::ChartId;
use crate::message::Message;
use crate::pane_state::PaneKind;
use iced::animation::Easing;
use iced::widget::canvas::path::lyon_path::{PathEvent, iterator::PathIterator};
use iced::widget::{canvas, pane_grid, stack};
use iced::{
    Animation, Color, Element, Event, Fill, Point, Rectangle, Renderer, Theme, mouse, window,
};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const SWEEP_DURATION: Duration = Duration::from_millis(340);
const BORDER_WIDTH: f32 = 2.0;

pub(super) enum ChartHighlightSurface<'a> {
    Grid {
        panes: &'a pane_grid::State<PaneKind>,
        dragging: Option<pane_grid::Pane>,
    },
    Detached(ChartId),
}

impl TradingTerminal {
    pub(super) fn view_with_chart_highlights<'a>(
        &'a self,
        content: Element<'a, Message>,
        surface: ChartHighlightSurface<'a>,
    ) -> Element<'a, Message> {
        // Keep the grid and its chart interaction state mounted across preference changes.
        let layers = stack![content].width(Fill).height(Fill);
        if !self.active_symbol_highlight_enabled {
            return layers.into();
        }

        let highlights = ChartHighlights::new(self, surface);
        layers
            .push(canvas(highlights).width(Fill).height(Fill))
            .into()
    }
}

struct ChartTarget {
    id: ChartId,
    pane: Option<pane_grid::Pane>,
    active: bool,
}

struct ChartHighlights<'a> {
    symbol: &'a str,
    charts: Vec<ChartTarget>,
    layout: Option<&'a pane_grid::Node>,
    spacing: f32,
    min_size: f32,
    radius: f32,
}

impl<'a> ChartHighlights<'a> {
    fn new(terminal: &'a TradingTerminal, surface: ChartHighlightSurface<'a>) -> Self {
        let symbol = terminal.active_symbol.as_str();
        let visible = !symbol.is_empty() && !terminal.symbol_key_is_hidden(symbol);
        let target = |id, pane| ChartTarget {
            id,
            pane,
            active: visible
                && terminal
                    .charts
                    .get(&id)
                    .is_some_and(|chart| chart.symbol == symbol),
        };

        let (charts, layout) = match surface {
            ChartHighlightSurface::Detached(id) => (vec![target(id, None)], None),
            ChartHighlightSurface::Grid { panes, dragging } => {
                let maximized = panes.maximized();
                let charts = panes
                    .iter()
                    .filter_map(|(pane, kind)| {
                        let PaneKind::Chart(id) = kind else {
                            return None;
                        };
                        if dragging == Some(*pane) || maximized.is_some_and(|p| p != *pane) {
                            return None;
                        }
                        Some(target(*id, Some(*pane)))
                    })
                    .collect();
                (charts, maximized.is_none().then(|| panes.layout()))
            }
        };
        Self {
            symbol,
            charts,
            layout,
            spacing: terminal.pane_border_thickness,
            min_size: terminal.pane_grid_min_size(),
            radius: terminal.pane_corner_radius,
        }
    }
}

#[derive(Default)]
struct HighlightState {
    symbol: String,
    now: Option<Instant>,
    sweeps: BTreeMap<ChartId, Animation<bool>>,
}

impl HighlightState {
    fn advance(&mut self, highlights: &ChartHighlights<'_>, now: Instant) -> bool {
        self.now = Some(now);
        let changed = self.symbol != highlights.symbol;
        if changed {
            highlights.symbol.clone_into(&mut self.symbol);
        }

        self.sweeps.retain(|id, sweep| {
            let Some(chart) = highlights.charts.iter().find(|chart| chart.id == *id) else {
                return false;
            };
            // A watchlist selection can replace the symbol in the same chart.
            // Start a new sweep there, but reverse interrupted pane switches in place.
            if changed && chart.active && sweep.value() {
                return false;
            }
            sweep.go_mut(chart.active, now);
            chart.active || sweep.is_animating(now)
        });
        for chart in highlights.charts.iter().filter(|chart| chart.active) {
            self.sweeps.entry(chart.id).or_insert_with(|| {
                Animation::new(false)
                    .duration(SWEEP_DURATION)
                    .easing(Easing::EaseOutQuad)
                    .go(true, now)
            });
        }
        self.sweeps.values().any(|sweep| sweep.is_animating(now))
    }
}

impl canvas::Program<Message> for ChartHighlights<'_> {
    type State = HighlightState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return None;
        };
        state
            .advance(self, *now)
            .then(canvas::Action::request_redraw)
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let Some(now) = state.now.filter(|_| !state.sweeps.is_empty()) else {
            return Vec::new();
        };
        // Use the same regions as PaneGrid so the outline surrounds the title bar
        // and body together, independent of widget padding and divider visibility.
        let regions = self
            .layout
            .map(|layout| layout.pane_regions(self.spacing, self.min_size, bounds.size()));
        let mut frame = chart_highlight_frame(renderer, bounds);
        for chart in &self.charts {
            let Some(sweep) = state.sweeps.get(&chart.id) else {
                continue;
            };
            let region = match (&regions, chart.pane) {
                (Some(regions), Some(pane)) => {
                    let Some(region) = regions.get(&pane) else {
                        continue;
                    };
                    *region
                }
                _ => Rectangle::with_size(bounds.size()),
            };
            draw_chart_highlight(
                &mut frame,
                region,
                self.radius,
                theme.palette().primary,
                sweep.interpolate(0.0, 1.0, now),
            );
        }
        vec![frame.into_geometry()]
    }
}

/// iced 0.14's software renderer translates the geometry clip twice for an
/// offset canvas. Extend the clip to cover both origins. The pane paths still
/// use local coordinates and stay entirely inside their own bounds.
pub(crate) fn chart_highlight_frame(renderer: &Renderer, bounds: Rectangle) -> canvas::Frame {
    let clip = Rectangle::with_size(bounds.size()).expand([bounds.y.abs(), bounds.x.abs()]);
    canvas::Frame::with_bounds(renderer, clip)
}

pub(crate) fn draw_chart_highlight(
    frame: &mut canvas::Frame,
    region: Rectangle,
    corner_radius: f32,
    accent: Color,
    progress: f32,
) {
    let rect = region.shrink(BORDER_WIDTH / 2.0);
    if progress <= 0.0 || rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    // Cover the outer edge so damage tracking also repaints the whole stroke on exit.
    let tint =
        canvas::Path::rounded_rectangle(region.position(), region.size(), corner_radius.into());
    frame.fill(&tint, accent.scale_alpha(0.035 * progress));
    let radius = (corner_radius - BORDER_WIDTH / 2.0).max(0.0);
    let outline = canvas::Path::rounded_rectangle(rect.position(), rect.size(), radius.into());
    let stroke = canvas::Stroke::default()
        .with_width(BORDER_WIDTH)
        .with_line_cap(canvas::LineCap::Round)
        .with_color(accent.scale_alpha(0.85 * progress.sqrt()));
    if progress >= 1.0 {
        frame.stroke(&outline, stroke);
    } else {
        frame.stroke(&outline_prefix(&outline, progress), stroke);
    }
}

/// Trace the rounded outline clockwise at a constant distance per unit of progress.
fn outline_prefix(outline: &canvas::Path, progress: f32) -> canvas::Path {
    let segments = || {
        outline.raw().iter().flattened(0.1).filter_map(|event| {
            if let PathEvent::Line { from, to } = event {
                Some((from, to))
            } else {
                None
            }
        })
    };
    let perimeter: f32 = segments().map(|(from, to)| (to - from).length()).sum();
    let mut remaining = perimeter * progress;
    canvas::Path::new(|path| {
        for (index, (from, to)) in segments().enumerate() {
            if index == 0 {
                path.move_to(Point::new(from.x, from.y));
            }
            let length = (to - from).length();
            if length > remaining {
                let end = from.lerp(to, remaining / length);
                path.line_to(Point::new(end.x, end.y));
                break;
            }
            path.line_to(Point::new(to.x, to.y));
            remaining -= length;
        }
    })
}

#[cfg(test)]
mod tests;
