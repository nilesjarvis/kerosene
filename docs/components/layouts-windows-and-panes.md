# Layouts, Panes, And Windows

Kerosene has a main iced `pane_grid`, any number of optional Canvas workspaces,
and a set of auxiliary windows. The layout system is responsible for creating
panes, routing panes to views, saving every pane tree, restoring widget
instances, and keeping window state compatible across releases.

## Runtime Components

| Component | Key files | Responsibility |
| --- | --- | --- |
| Workspace identity and Canvas state | `src/canvas_state.rs` | `WorkspaceId`, stable Canvas IDs, independent pane trees, focus, window geometry. |
| Canvas lifecycle and view | `src/canvas_update.rs`, `src/canvas_views.rs` | Create/reopen Canvas windows and render the slim Canvas shell. |
| Pane definitions | `src/pane_state.rs` | Runtime `PaneKind` enum and pane defaults. |
| Pane creation | `src/pane_update/`, `src/pane_management.rs`, `src/add_widget_menu/` | Add-widget menu, insert/split helpers, pane focus behavior. |
| Pane interactions | `src/pane_interaction_update.rs`, `src/pane_interaction_update/min_size.rs` | Resize, drag/drop, click/focus, close cleanup, minimum sizing. |
| Pane rendering | `src/main_view/grid.rs`, `src/main_view/panes.rs` | Pane grid chrome and `PaneKind` to feature-view routing. |
| Saved layouts | `src/layout_update/`, `src/layout_persistence/`, `src/config/layouts.rs` | Save/load/import/export layout snapshots and restore widget configs. |
| Windows | `src/main_view/windows.rs`, `src/window_update.rs`, `src/window_chrome.rs` | Multi-window view routing, titles, size/position persistence, custom chrome. |
| Boot restoration | `src/app_boot/panes.rs`, `src/app_boot/windows.rs`, `src/app_boot/widget_configs.rs` | Rebuild panes, windows, and feature instances from config. |

## PaneKind

`PaneKind` is the runtime routing enum for the main pane grid and every Canvas
pane grid. It includes
instance-aware variants for multi-instance widgets:

- `Chart(ChartId)`
- `OrderBook(OrderBookId)`
- `LiveWatchlist(LiveWatchlistId)`
- `CompactWalletTracker(CompactWalletTrackerId)`
- `PositioningInfo(PositioningInfoId)`
- `SessionData(SessionDataId)`
- `TradeFeed(TradeFeedId)`
- `SpaghettiChart(SpaghettiChartId)`

It also includes singleton pane types:

- `Watchlist`
- `Portfolio`
- `Income`
- `BottomTabs`
- `OrderEntry`
- `AdvancedOrders`
- `Settings`
- `Calendar`
- `Liquidations`
- `LiquidationsDistribution`
- `TrackedTrades`
- `TelegramFeed`
- `Outcomes`
- `NewListings`
- `Updates` (market parameter and HIP-3 OI cap changes; shared singleton history)
- `HypeEtfs`
- `HypeUnstakingQueue`

When adding a pane type, update all of these surfaces:

- runtime `PaneKind`
- persisted `PaneKindConfig`
- add-widget menu section
- pane creation/update route
- `main_view/panes.rs` view dispatch
- layout persistence conversion
- boot default/widget config restoration if it owns instance state
- tests for layout compatibility or pane creation

## Main Pane Rendering

The Widgets dropdown includes **Order Entry** under **Tools** in both the main
window and Canvas workspaces. Selecting it starts the standard pane-placement
flow; `AddOrderEntryPane` is routed through `pane_update` to restore the pane.
Order Entry remains a singleton across workspaces: its menu entry shows **Open**
when present, and selecting it focuses the existing pane and opens its Canvas
window if needed.

`TradingTerminal::view_main` composes:

1. Account summary/top bar.
2. Optional ticker tape.
3. Optional widget-placement bar.
4. Main pane grid.
5. Toast overlay.
6. Alfred overlay.
7. Encrypted-credentials unlock overlay.
8. Status bar.

`main_view/grid.rs` builds a pane grid for a supplied `WorkspaceId`. It supplies
pane title bars, close controls, chart-specific buttons, add-widget
affordances, drag styling, resize events, and pane click messages. Pane IDs are
only unique inside their own iced pane grid, so pane interaction messages must
carry both `WorkspaceId` and `pane_grid::Pane`.

The global Appearance **Divider lines** toggle hides pane outlines, title-bar
separators, and resize highlight lines through the shared grid styles. It
applies to the main and Canvas grids without changing gaps or resize hit areas.
The account summary, custom window headers, and ticker tape also use the same
toggle for their borders and tape separators.

`main_view/panes.rs` is the final dispatch point:

```text
PaneKind::Chart(id) -> view_chart(id, chart_count)
PaneKind::OrderBook(id) -> view_order_book(id)
PaneKind::LiveWatchlist(id) -> view_live_watchlist(id)
PaneKind::CompactWalletTracker(id) -> view_compact_wallet_tracker(id)
...
```

Feature views should not infer target instance from global focus when a pane ID
exists. Pass IDs through messages.

## Add-Widget Flow

The add-widget menu uses:

- `add_widget_menu/` for body, sections, and UI components.
- `pane_management.rs` for insertion helpers and placement.
- `pane_update/` for message handling.

Selecting a pane widget enters a transient placement mode in the workspace
whose menu was opened. `BeginWidgetPlacement` records the requested
`AddWidgetKind`. Moving across a pane selects the nearest supported left,
right, or bottom edge from the cursor's relative position and shows that
half-pane preview only on the hovered pane. `PlaceWidget` carries the
`WorkspaceId`, focuses the clicked pane, and dispatches the existing
feature-specific add message with the inferred placement.
`CancelWidgetPlacement` or Escape exits without changing the layout. Pane
dragging and resizing are disabled while this mode is active. Already-open
singleton widgets skip placement and focus their existing pane.

Singleton panes such as `BottomTabs` should still be exposed here so users can
restore them after closing them. `BottomTabs` is presented to users as
Positions / History.

Adding a multi-instance pane usually allocates an ID, creates an instance in the
feature map, inserts the pane, optionally queues initial fetch tasks, and then
persists config.

## Pane Interaction Flow

`pane_interaction_update.rs` handles:

- `PaneResized`
- `PaneDragged`
- `PaneClicked`
- pane close messages

All four routes carry `WorkspaceId`; never resolve a bare pane ID across
multiple workspaces.

Important side effects:

- Chart click can update focus/primary chart and active symbol.
- Closing a pane must remove or preserve related feature instance state
  intentionally.
- Closing a chart can require detached-window cleanup or primary-chart
  reassignment.
- Closing order book/watchlist/session/positioning panes should remove the
  corresponding instance when it is no longer referenced.
- Resizes can require window minimum-size synchronization.

Minimum sizing lives under `pane_interaction_update/min_size.rs`. It prevents
important surfaces such as order entry from collapsing below usable dimensions.

## Saved Layouts

Saved layouts are user-named snapshots. They include:

- main pane tree and split ratios
- every Canvas pane tree, label, open/closed state, and best-effort window
  geometry
- active symbol and order form defaults
- active theme and custom themes
- ticker tape, favourites, alert toggles, and slippage settings
- order presets
- chart configs
- spaghetti chart configs
- order book configs
- live watchlists
- positioning info panes
- session data panes
- widget padding overrides

`layout_persistence.rs` applies a saved layout by:

1. Normalizing active symbol and order kind.
2. Applying theme/order/favourite/alert settings.
3. Restoring chart and spaghetti instances.
4. Closing detached chart windows for missing charts.
5. Closing the prior Canvas windows and restoring the saved Canvas workspaces.
6. Restoring the main pane tree.
7. Applying widget padding.
8. Restoring order books, live watchlists, positioning info, and session data
   across all workspace trees.
9. Queuing refresh tasks for open data-dependent panes.
10. Syncing chart colors and chart display preferences.

Loaded and imported layouts normalize Canvas geometry and repair duplicate
Canvas or multi-instance widget IDs before runtime instances are rebuilt. This
keeps identically numbered chart panes in separate workspaces independent.

Saved layout application should preserve compatibility with old configs. If a
new pane cannot be restored safely, prune it rather than panicking.
Detached-only spaghetti instances are excluded from both named layouts and the
synthetic `last` layout so loading a workspace cannot convert detached windows
into docked panes. Replacing layout-owned spaghetti instances also advances a
runtime epoch that fences their outstanding REST and websocket events.

## Built-In Layouts

The layout dropdown keeps built-in dynamic/preset layouts in a separate section
from user-named snapshots. Built-in selection is routed through
`layout_update/built_in.rs`; these entries are not inserted into
`saved_layouts`. Each built-in row also has a detach action. The normal row
action replaces the main workspace, while detach refreshes the same ranked data,
allocates fresh chart IDs, and opens the generated pane tree as a new Canvas
without changing the main pane tree, active layout name, active symbol, or
primary chart. This action is intentionally limited to built-in dynamic/preset
entries; saved-layout rows retain their existing load, rename, and delete
actions. Detach uses the shared short-lived market-context cache and can merge
recent in-memory watchlist/chart contexts when individual market families are
rate limited. It opens when at least eight rankable markets remain, while the
normal main-workspace action retains the stricter complete-refresh requirement.

The built-in dynamic layouts refresh exchange market contexts when selected:

- `Top 8 by 24h Volume` ranks the current visible and user-selectable perp/spot
  universe by `dayNtlVlm`.
- `Top 8 by Open Interest` ranks visible and user-selectable perpetual markets
  by USD-notional open interest (`openInterest * markPx`). Spot and outcome
  markets are excluded because they do not expose perpetual open interest.
- `Top 8 by 24h Gain %` ranks visible and user-selectable perpetual markets by
  positive percentage change from `prevDayPx` to `markPx`. Markets without a
  positive finite gain, plus spot and outcome markets, are excluded.

All three replace the main workspace with a balanced four-column by two-row
chart grid. Rank order is row-major: the four highest-ranked markets occupy the
top row and ranks five through eight the bottom row. Several perpetual dexes can
list the same underlying asset (HIP-3), so contracts for one asset are collapsed
to the single highest-24h-volume contract before ranking; each coin appears at
most once in the grid. Incomplete market-family responses and responses with
fewer than eight ranked markets leave the current workspace unchanged.

`BuiltInLayoutState` tracks the active built-in entry, its in-flight refresh,
and a request generation so stale market-context responses cannot replace a
newer selection. This state is runtime-only. Selecting an entry again recomputes
it from refreshed market data; saving it under a user name intentionally creates
a static snapshot of the generated grid.

## Config Wire Types

Runtime layout types are not serialized directly. Persisted wire types live in
`src/config/layouts.rs` and `src/config/panes.rs`:

- `SavedLayout`
- `CanvasConfig`
- `PaneLayoutConfig`
- `PaneKindConfig`
- `AxisConfig`
- `WidgetPaddingConfig`
- `ChartConfig`
- `OrderBookConfig`
- `PositioningInfoConfig`
- `SessionDataConfig`
- `SpaghettiChartConfig`
- `DetachedChartWindowConfig`

This split allows runtime structs to change while preserving config
compatibility.

## Windows

Kerosene is an iced daemon app, so the runtime can render more than one window.
`main_view/windows.rs` routes `window::Id` values to:

- main trading terminal
- Canvas workspaces
- settings
- screener
- journal
- combined portfolio
- Console (read-only network activity; see [Console](console.md))
- wallet tracker
- wallet details
- TWAP details
- advanced-order history details
- chart screenshot
- PnL cards
- detached charts

`window_title` mirrors this routing and creates context-specific titles such as
`Kerosene TWAP #...` or `Kerosene Chart - HYPE 1h`.

The Combined Portfolio window is a separate watch-only surface. It persists its
own wallet list and geometry, fetches each wallet's portfolio history in
parallel, and aligns the cumulative PnL series by timestamp before rendering an
aggregate. It does not change the active trading account or access agent keys.

`window_update.rs` owns size, move, close, and open-window state. When opening a
new window, the update module should store the returned `window::Id` in the
owning feature state so later messages can target it.

## Canvas Workspaces

A Canvas is an independently arranged pane grid intended for multi-monitor
setups. Creating one allocates a stable `CanvasId`, a new chart instance, and a
window. Canvas widgets use the same global feature maps as main-window widgets,
but every multi-instance widget receives its own globally unique instance ID.
Trading account, active symbol/order context, theme, and settings remain global.
Detaching a built-in layout uses this same lifecycle and creates a named Canvas
containing the generated multi-chart grid, so it can be moved to another monitor
and later reopened from the Widgets dropdown.

The Canvas toolbar intentionally stays small: it contains the pane-widget
dropdown and an automatic label at the right. Main-shell actions such as ticker
tape and auxiliary-window launchers remain in the main window's dropdown.
Existing singleton pane restrictions apply across the main workspace and every
Canvas. Selecting a singleton that lives in a hidden Canvas reopens and focuses
that Canvas.

Closing a Canvas window does not delete it. Its pane tree and widget instances
remain in runtime/config, and the main Widgets dropdown lists it so it can be
opened again. A Canvas is only replaced when a saved layout containing a
different Canvas set is applied or config is cleared. Window size and position
are restored on a best-effort basis; platform window managers may adjust them.
Canvas trees containing only pane types from a newer Kerosene version cannot be
rendered by an older build, but are retained unchanged in the next config or
layout snapshot instead of being discarded.

Window focus updates `last_focused_workspace`. Workspace hotkeys, chart
timeframe targeting, Alfred, and focused-widget padding use that value, while
keyboard events from detached non-workspace windows retain their specialized
handling. Escape clears chart editors, quick-order forms, and drawing tools only
in the workspace window that received the key event.

## Detached Charts

Detached charts use the same chart instance model as inline chart panes but
render through a `ChartSurfaceId::Detached(window_id)`. This lets one
`ChartInstance` maintain per-surface interaction state while sharing symbol,
timeframe, candle data, overlays, and preferences.

Detach/close behavior must keep these maps consistent:

- `charts`
- `detached_chart_windows`
- `chart_surface_viewports`
- persisted detached chart configs

## Custom Window Chrome

`window_chrome.rs` and `main_view/title_bar.rs` handle platform-aware chrome.
The title-bar module owns main/auxiliary framing and control placement, with
separate `controls`, `icons`, and `resize` modules. Linux and macOS share content
selection and framing; only Linux adds the existing edge/corner resize overlay.
Onboarding layout lives in `main_view/onboarding.rs`, with its canvas programs
and drawing helpers in `main_view/onboarding/animation.rs`.
Settings can enable custom chrome where supported. The setting may require
a restart before all windows use the new decorations. PnL visibility,
[market alerts](settings-preferences-and-theme.md#market-alerts), sound,
and desktop notifications appear in the custom title bar while it is active.
With native decorations they join the account summary's action row.
The summary reserves their width when wrapping its actions, including
disconnected, loading, and error states. Placement follows the active chrome
mode when a preference change is waiting for a restart. Platform-specific
behavior:

- Linux can apply decoration changes live.
- macOS may require restart for OS bar preference changes.
- Windows always uses native decorations and hides the unsupported custom
  chrome toggle. It also validates restored positions against the current
  virtual desktop and centers off-screen windows.
- Packaged Windows builds use `windows_subsystem = "windows"` and platform
  resources.

## Tests To Check

Use focused tests when changing this area:

- `src/app_boot/chart_instances/tests.rs`
- tests in `src/canvas_update.rs`
- `src/layout_persistence/snapshots/layout_tree/tests.rs`
- `src/layout_persistence/snapshots/widgets/**`
- `src/pane_interaction_update/tests.rs`
- tests in `src/pane_interaction_update/min_size.rs`
- `src/config/tests/**` for serialization and legacy compatibility
- `src/app_update/routing/tests/**` when adding pane/window messages

At minimum, run `cargo check` after UI-only pane changes.
