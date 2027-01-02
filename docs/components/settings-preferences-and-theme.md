# Settings, Preferences, And Themes

Settings and preferences translate user configuration into runtime state,
persisted config, and chart/UI synchronization. This area includes themes,
fonts, pane chrome, chart visuals, hotkeys, sounds, read-data provider, risk
filters, secret storage controls, integrations, layouts, and notifications.

## Component Map

| Component | Key files | Responsibility |
| --- | --- | --- |
| Settings state/update | `src/settings_state.rs`, `src/settings_update.rs` | Settings window tab selection and lifecycle. |
| Settings views | `src/settings_views/` | Themes, layouts, risk, integrations, network, storage, hotkeys, sidebar. |
| Preferences update | `src/preferences_update.rs`, `src/preferences_update/` | Persist preference changes and synchronize affected runtime systems. |
| Theme system | `src/app_theme.rs`, `src/app_theme/`, `src/config/themes.rs` | Built-in and custom themes, extended palettes, chart colors. |
| Fonts | `src/app_fonts.rs`, `src/config/fonts.rs`, `src/preferences_update/fonts.rs` | Bundled fonts, imported fonts, iced font settings. |
| Hotkeys | `src/hotkey_state/`, `src/preferences_update/hotkeys/`, `src/settings_views/hotkeys.rs` | Action catalog, recording, matching, execution, display. |
| Sound | `src/sound/`, `src/preferences_update/sounds.rs` | Built-in/generated/custom sounds, HUD sounds, volume, import. |
| Risk settings | `src/risk_state/`, `src/settings_views/risk/` | Muted tickers, market universe, denomination, market slippage, optimistic updates. |

## Display time zone

Choose a city or UTC from the upper-right selector in the main window or a
candlestick chart. Both selectors control every workspace and detached window.
Kerosene saves the preference across restarts. City offsets follow the IANA
rules for the instant shown, including daylight-saving transitions.

| Surface | What follows the selected city |
| --- | --- |
| Candlestick charts | Axis dates and times, crosshair, HUD clock, trade and funding tooltips, 24-hour reference candle, and exported charts |
| Account and orders | Trade, funding and transfer histories, hourly interest payments and alerts, advanced order completion, and structured outcome expiry and resolution deadlines |
| Portfolio and journal | PnL hover times, daily return rows, month- and year-to-date boundaries, trade detail and fill markers, sync times, and weekday/hour analytics |
| Calendar | Event times, day headings, the Today filter, and next-event summary |
| Market data and feeds | Order book snapshots, positioning updates, listings, market updates, ETF update times, unstaking unlocks, and X posts and refresh times |
| App and exports | Status clock, network console, chart capture metadata and suggested image filenames |

Exchange sessions and their named venue clocks follow the exchange calendar.
Contract names and published settlement rules retain their source wording.
Date-only filings, ETF valuation dates, and provider-defined UTC reporting
periods retain their financial meaning. Elapsed times, funding countdowns,
candle intervals, and the exchange timestamps used for trading are independent
of the display preference.

## Settings Window

The settings window is routed through `main_view/windows.rs` and
`settings_update.rs`.

Current settings tabs include:

- Themes
- Layouts
- Risk
- Integrations
- Network
- Storage
- Hotkeys

View modules are split by tab. The deprecated settings pane remains available
for compatibility but the window is the primary settings surface.

Settings > Network owns the optional [Hyperliquid proxy pool](../operations/hyperliquid-proxies.md).
Its enable switch, masked URL input, unlimited removable list, and persistence
status live in `settings_state::HyperliquidProxySettings`, `settings_update/proxy.rs`,
and `settings_views/network.rs`.

## Preferences Update Flow

Settings > Integrations owns [custom builder codes](../builder-codes.md): a
global builder address, explicit fee and enable switch, with per-account
approval checks and a main-wallet browser approval flow. Builder settings
messages route to `settings_update/builder.rs`; callbacks bind to the account,
builder and generation. Integrations content scrolls to keep the settings
usable in the standard window size.

Preference changes usually follow this shape:

```text
view emits Message
  -> app_update/routing.rs routes to Preferences or Settings
  -> preferences_update.rs normalizes value
  -> runtime state changes
  -> affected charts/windows/widgets are synchronized
  -> persist_config()
  -> optional Task for import, refresh, or window sizing
```

Normalization functions live in `config/schema.rs` and related config modules.
Use them before storing values such as UI scale, chart effect strength, pane
border thickness, widget padding, popup scale, and market slippage.

## Theme System

Themes are split into:

- built-in theme definitions under `app_theme/`
- custom theme config under `config/themes.rs`
- runtime mapping in `app_theme.rs`

`TradingTerminal::theme()` constructs a palette from the current preferences; it
does not apply settings or synchronize state. Call it where the resulting theme
is consumed, rather than as setup for state-only update helpers.

Theme changes call:

- `apply_chart_theme_colors`
- chart visual sync helpers
- config persistence

Chart colors are derived from the active theme through
`app_theme/chart_colors.rs` so bullish/bearish semantics stay consistent across
charts and market widgets.

Settings > Themes > Custom Themes includes the bundled **Hyperdash** preset,
inspired by Hyperdash's warm charcoal panels, orange actions, muted warm gray
labels, and teal/red market colors. Its candle overrides use the reference's
darker green and crimson. `app_theme/hyperdash.rs` supplies the matching panel,
hover, and control colors while the preset retains its default base palette;
editing that palette uses the normal custom-theme color generation instead.
The existing config normalization adds Hyperdash to older configurations without
changing the active theme or replacing an existing preset with the same name.

The bundled **TradingView** preset follows the classic dark chart appearance in
[FXOpen's TradingView screenshot](https://fxopen.com/cn-hk/assets/images/tradingview/tradingview-dark.png):
navy chart backgrounds, cool gray labels, blue actions and line charts, and
teal/red candles. It is available under Settings > Themes > Custom Themes.
`app_theme/tradingview.rs` supplies matching panel and control shades while the
base palette is unchanged; user edits fall back to generated custom-theme
shades. Config normalization adds the preset to older configurations once,
preserves existing customizations, and keeps the active theme unchanged. The
screenshot is a visual reference, not a bundled application asset.

The bundled **Papertrade** preset reproduces the light palette of
[papertrade.xyz](https://papertrade.xyz/) and its
[exchange](https://exchange.papertrade.xyz/), sampled on 2026-10-19. Select it
under Settings > Themes > Custom Themes. `app_theme/papertrade.rs` maps the
source's cream surfaces, warm brown labels, ochre actions, forest green buys,
and burgundy sells to iced's extended palette. Pane and chart backgrounds stay
cream instead of using generated gray shades. Line charts use the source's
dark ink and beige area fill; candles retain green/red direction semantics.
Editing any base palette color returns to normal custom-theme shade generation.
Existing configurations receive the preset without changing their active theme
or overwriting a customized Papertrade preset.

| Papertrade CSS token | Kerosene role | Color |
| --- | --- | --- |
| `--pt-body`, `--pt-panel`, `--pt-chart-plot` | Background / pane bodies | `#F4ECD8` |
| `--pt-page`, `--pt-header` | Recessed surfaces | `#EDE5D0` |
| `--pt-panel-raised` | Raised controls | `#FAF6ED` |
| `--pt-ink`, `--pt-chart-ink` | Text / chart line | `#2A2520` |
| `--pt-ink-muted` | Secondary labels | `#7A7060` |
| `--pt-border`, `--pt-chart-area` | Borders / chart area fill | `#D4CBBA` |
| `--pt-auth-action`, `--pt-accent-warm` | Primary actions | `#7A6235` |
| `--pt-pos` / `--pt-neg` | Buy / sell | `#2D5F3A` / `#8B2020` |
| `--pt-warning` | Warning | `#9C6A00` |

Reference captures are saved with the project:
[landing desktop](../../assets/screenshots/papertrade/landing-desktop.png),
[landing mobile](../../assets/screenshots/papertrade/landing-mobile.png), and
[exchange desktop](../../assets/screenshots/papertrade/exchange-desktop.png).
The exchange was captured in a fresh browser without a connected wallet.
[Source styles](../../assets/screenshots/papertrade/source-styles.json) record
computed CSS tokens, font declarations, and source stylesheet URLs.
The [Kerosene preview](../../assets/screenshots/papertrade/kerosene-preview.png)
shows the theme with Inter in an isolated, wallet-free desktop smoke test.

Both sites use **Inter** for UI text; the landing wordmark is an SVG, not a
separate text font. Kerosene already embeds `assets/fonts/Inter-Variable.ttf`
with its SIL Open Font License. To match the typography, select **Inter** under
Settings > Themes > Fonts > Display Font, then restart. The separate
Monospace Font selector also offers Inter for matching numeric readouts, though
Inter is proportional. Theme selection leaves both font preferences unchanged.

**Papertrade UwU** is a separate preset in the same Custom Themes list, sampled
from the exchange's Settings > UwU Mode on 2026-10-19. Its source palette uses
`#0D1229` for the page, `#171D3D` for panels, `#272F5A` for raised surfaces,
`#F4EAF2` for text, `#E4B4CE` for primary actions, and `#91D8BD` / `#F0A0B2`
for buy/sell controls. `app_theme/papertrade_uwu.rs` preserves those surface
shades and uses the gradient's lavender endpoint (`#C5C9F2`) for hovered primary
controls. Iced palette pairs use solid colors, so the source's button gradients
are represented by their endpoints. The site's illustrated scenes remain visual
references; the preset applies its UI and chart colors.

Chart candles use the source's brighter `#82DEB0` / `#FF91A7`, while line charts
use `#F1F3FF` with a `#DCE5FF` fill. Warnings use the dark chart's `#F0D09A`
instead of the light-mode ochre still inherited by the site's general warning
token. Inter remains an independent, already bundled font choice. Older
configurations gain the preset once, keeping the active theme and existing
customizations. Base palette edits use the generated custom-theme shades.

References: [UwU desktop](../../assets/screenshots/papertrade/uwu-desktop.png),
[UwU-less desktop](../../assets/screenshots/papertrade/uwu-less-desktop.png), and
[computed CSS tokens](../../assets/screenshots/papertrade/uwu-styles.json).
Both captures use a fresh browser with no connected wallet.
The [Kerosene UwU preview](../../assets/screenshots/papertrade/kerosene-uwu-preview.png)
shows the preset and Inter in an isolated desktop smoke test.

### Window Transparency and Blur

Appearance settings include an opt-in `Transparency` toggle and a background
opacity slider. Transparency is off by default; when enabled, the default
background opacity is 82% and the supported range is 35–95%. The active theme
reduces alpha only for its background palette and background-surface variants,
so text, bullish/bearish colors, warnings, and other semantic accents remain
opaque and legible.

All Kerosene windows are created with alpha-capable native surfaces because
iced does not expose a runtime native-transparency toggle. The persisted
preference still controls whether any transparency is rendered: disabled themes
remain fully opaque, while enabling or adjusting the setting updates open and
future app windows immediately. The app clear color and the main/Canvas outer
shells avoid adding extra opaque layers behind translucent pane surfaces.

On macOS and compatible Linux Wayland compositors, the transparency controls
also expose an opt-in `Blur background` toggle. On Linux, Kerosene probes the
Wayland registry for the `org_kde_kwin_blur_manager` protocol used by winit. If
the active compositor does not advertise it (including GNOME/Mutter and X11),
the control is disabled and marked unavailable instead of silently accepting a
no-op setting. Newly opened auxiliary windows use the current choice; because
iced sets native blur only when a window is created, already-open windows
(including the main window) require an application restart after this toggle
changes. Blur remains off by default and has no visible effect while
transparency is disabled.

## Chart Visual Preferences

In **Settings > Themes > Appearance > Chart Style**, turn on **Highlight
active symbol on charts** to see which candlestick charts match the symbol
used by order entry and linked widgets. The Appearance preview shows the
theme accent, thicker outline and subtle tint. The outline stays visible
with divider lines turned off.

All timeframes showing the same primary market highlight together, including
charts in Canvas workspaces and detached windows. Comparison series and
other markets with the same ticker do not count as matches. Switching symbols
traces the new outline clockwise while the previous one recedes.

`Message::ToggleActiveSymbolHighlight` routes to Preferences. The
`main_view/chart_highlight.rs` overlay uses the window's redraw events during
the transition and leaves chart input and layout unchanged.

Chart preferences include:

- dotted background and opacity
- theme-aware gradient background
- hollow candle mode
- fisheye effect and strength
- chromatic aberration and strength
- edge blur and strength
- crosshair style, guides, and scale
- HUD readout elements
- HUD order sound and volume
- HUD UI sounds

Preference updates modify top-level state, call chart sync helpers, and persist
config. The sync helpers push the preference values into existing chart
instances so changes are visible without restarting.

## Fonts

Kerosene embeds bundled display and monospace fonts and supports imported
custom fonts.

Key paths:

- `app_fonts.rs`
- `config/fonts.rs`
- `preferences_update/fonts.rs`
- `settings_views/themes/fonts.rs`

Imported fonts are copied to the platform config directory and referenced by a
safe stored file name. Do not persist arbitrary user-supplied paths.

## Pane Chrome And UI Scale

User-adjustable chrome includes:

- UI scale
- pane border thickness
- divider line visibility
- pane corner radius
- outer widget border
- default widget padding
- focused widget padding
- custom window chrome
- window transparency, background opacity, and supported native background blur

Changes that affect minimum usable layout dimensions should call
`sync_main_window_min_size`.

Settings > Themes > Appearance > Interface includes **Divider lines**, enabled
by default. Turning it off hides widget outlines, title-bar separators, and
hovered/active resize lines in the main window and Canvas workspaces. It also
hides the account summary and custom title-bar borders, plus the ticker tape's
outline, item separators, and exchange-stat separator. The
**Divider** slider still sets the gap in pixels; resizing, dragging, corner
radii, padding, and rules inside widgets keep their existing behavior.

`Message::TogglePaneDividers` routes to preferences and persists the global
`pane_dividers_enabled` config field. Older configs default to visible lines,
and the Appearance preview updates immediately. Drag-and-drop placement
highlights remain visible when divider lines are hidden.

## Hotkeys

Hotkeys are configured in settings and executed through keyboard subscriptions.

Key modules:

- `hotkey_state/display.rs`
- `hotkey_state/groups.rs`
- `hotkey_state/matching.rs`
- `preferences_update/hotkeys/`
- `settings_views/hotkeys.rs`

Hotkeys can execute actions such as toggling Alfred, changing chart timeframes,
placing commands, or focusing tools. Recording state is stored in
`recording_hotkey_for`.

Keyboard events become messages first; actions should still route through the
same update modules as button clicks.

## Sound And Notifications

Sound state includes:

- global sound enabled
- HUD order sound
- custom HUD order sound file
- HUD order sound volume
- chart HUD UI sounds

`sound.rs` queues audio, uses `rodio` where available, and falls back to
platform sounds where needed. Imported sounds are copied to the config sound
directory and referenced safely.

Desktop notifications use `notify-rust` and are controlled by notification
toggles. Notification text should not include secrets.

### Market alerts

Select the alarm clock in the upper-right corner of the main window to turn
market alerts on or off. While Kerosene is running, it requests a desktop
notification and plays a double chime **5 minutes and 1 minute** before each
London, Tokyo, and New York market open and close. The alarm clock controls
both channels independently of the adjacent sound and notification switches.
The operating system can still silence or block notifications.

`ToggleMarketSessionAlerts` goes through the chrome update handler. The existing
one-second `StatusBarTick` checks each new minute against the status bar's
exchange calendars, including holidays, daylight saving changes and early
closes. Tokyo's lunch break is part of the same session. Reminders show the
exchange's local time and skip unavailable dates. Starting the app or waking
the machine after a reminder has passed does not replay old alerts.

## Risk Preferences

Risk settings include:

- muted tickers
- market universe
- display denomination
- market slippage
- optimistic account updates

Risk preferences feed into symbol search, account views, market widgets, and
order automation. Hidden/muted symbols should be filtered before subscriptions,
rows, or trading automation are created.

Market-universe selection is a reversible visibility filter. It must not remove
favourites, fixed widget symbols, comparison series, or their saved-layout
configuration; those items become visible and reload when the universe is
widened again. Muting remains the destructive risk-control path for a ticker.

## Read Data Provider

`ReadDataProvider` controls whether read paths use Hyperliquid or Hydromancer
where supported.

Changing provider:

- updates `read_data_provider`
- updates chart backfill source
- clears journal chart snapshot cache
- persists config
- warns if Hydromancer is selected without an API key
- reloads chart backfills
- refreshes account data

This setting is a runtime behavior change, not just a cosmetic preference.

The integrations settings also include `hydromancer_realtime_position_pnl_enabled`.
When enabled and a Hydromancer API key is saved, Kerosene subscribes to
Hydromancer `l2Book` ticks for currently visible open perp positions and uses
the same book-mid prices as Tick candles for the positions widget's mark, value,
uPnL, and total PnL. This is independent of the global read-data provider
selection.

## Storage Settings

Storage settings include:

- credential storage mode
- encrypted secret unlock/apply controls
- config clearing
- credential status

See [Security And Secrets](../operations/security-and-secrets.md) for the
secret-storage model.

## Tests To Check

Use focused tests in:

- `src/config/tests/**`
- `src/config/fonts/tests.rs`
- `src/config/hotkeys/tests/**`
- `src/config/themes/**/tests`
- `src/preferences_update/hotkeys/keyboard/tests.rs`
- `src/preferences_update/**/tests` where present
- `src/sound/tests.rs`
- `src/risk_state/**/tests`
- `src/app_theme/**/tests` where present

For UI-only settings changes, run `cargo check`. For config schema or
normalization changes, add serialization/default tests.
