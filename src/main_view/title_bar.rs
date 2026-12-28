mod controls;
mod icons;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod resize;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use crate::app_state::TradingTerminal;
use crate::message::Message;
use controls::chrome_toggle_button;
#[cfg(target_os = "linux")]
use controls::{WindowButtonKind, window_chrome_button};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use iced::mouse;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use iced::widget::{Space, container, mouse_area};
use iced::widget::{column, pick_list, row, text, tooltip};
use iced::{Alignment, Element, window};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use iced::{Fill, Length};
#[cfg(target_os = "linux")]
use icons::{CLOSE_ICON_SVG, MAXIMIZE_ICON_SVG, MINIMIZE_ICON_SVG};
use icons::{
    MARKET_ALERTS_OFF_ICON_SVG, MARKET_ALERTS_ON_ICON_SVG, NOTIFICATIONS_OFF_ICON_SVG,
    NOTIFICATIONS_ON_ICON_SVG, PNL_HIDDEN_ICON_SVG, PNL_VISIBLE_ICON_SVG, SOUND_OFF_ICON_SVG,
    SOUND_ON_ICON_SVG,
};

// ---------------------------------------------------------------------------
// Main Window Title Bar
// ---------------------------------------------------------------------------

const TITLE_BAR_HEIGHT: f32 = 34.0;
pub(crate) const TIME_ZONE_PICKER_WIDTH: f32 = 108.0;
pub(crate) const STATUS_TOGGLES_WIDTH: f32 =
    TIME_ZONE_PICKER_WIDTH + 4.0 * controls::CHROME_TOGGLE_BUTTON_WIDTH;
#[cfg(target_os = "macos")]
const MACOS_TRAFFIC_LIGHT_SPACER: f32 = 72.0;

impl TradingTerminal {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(crate) fn view_main_window(&self, window_id: window::Id) -> Element<'_, Message> {
        if !self.custom_window_chrome_active {
            if !self.app_onboarding_dismissed {
                return self.view_onboarding();
            }
            return self.view_main();
        }

        let content = if !self.app_onboarding_dismissed {
            self.view_onboarding_with_top_bar(self.view_window_title_bar(window_id, false))
        } else {
            self.view_main_with_top_bar(self.view_main_chrome_header(window_id))
        };
        self.view_with_resize_handles(window_id, content)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    pub(crate) fn view_main_window(&self, _window_id: window::Id) -> Element<'_, Message> {
        if !self.app_onboarding_dismissed {
            return self.view_onboarding();
        }

        self.view_main()
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(crate) fn view_window_chrome<'a>(
        &'a self,
        window_id: window::Id,
        content: Element<'a, Message>,
    ) -> Element<'a, Message> {
        if !self.custom_window_chrome_active {
            return content;
        }

        let framed_content: Element<'a, Message> = column![
            container(self.view_window_title_bar(window_id, false))
                .width(Fill)
                .style(|theme| {
                    crate::account_views::account_summary_bar_style(
                        theme,
                        self.pane_dividers_enabled,
                    )
                }),
            content
        ]
        .width(Fill)
        .height(Fill)
        .into();

        self.view_with_resize_handles(window_id, framed_content)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    pub(crate) fn view_window_chrome<'a>(
        &'a self,
        _window_id: window::Id,
        content: Element<'a, Message>,
    ) -> Element<'a, Message> {
        content
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn view_main_chrome_header(&self, window_id: window::Id) -> Element<'_, Message> {
        container(
            column![
                self.view_window_title_bar(window_id, true),
                container(self.view_account_summary())
                    .width(Fill)
                    .height(Length::Fixed(self.account_summary_bar_height()))
            ]
            .width(Fill),
        )
        .width(Fill)
        .style(|theme| {
            crate::account_views::account_summary_bar_style(theme, self.pane_dividers_enabled)
        })
        .into()
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn view_window_title_bar(
        &self,
        window_id: window::Id,
        show_status_toggles: bool,
    ) -> Element<'_, Message> {
        let drag_region = mouse_area(
            Space::new()
                .width(Fill)
                .height(Length::Fixed(TITLE_BAR_HEIGHT)),
        )
        .on_press(Message::WindowDrag(window_id))
        .interaction(mouse::Interaction::Grab);

        #[cfg(target_os = "linux")]
        let title_bar = {
            let mut controls = row![drag_region].align_y(Alignment::Center);

            if show_status_toggles {
                controls = controls.push(self.view_chrome_status_toggles());
            }

            controls
                .push(window_chrome_button(
                    MINIMIZE_ICON_SVG,
                    "Minimize",
                    Message::WindowMinimize(window_id),
                    WindowButtonKind::Default,
                ))
                .push(window_chrome_button(
                    MAXIMIZE_ICON_SVG,
                    "Maximize",
                    Message::WindowToggleMaximize(window_id),
                    WindowButtonKind::Default,
                ))
                .push(window_chrome_button(
                    CLOSE_ICON_SVG,
                    "Close",
                    Message::WindowClose(window_id),
                    WindowButtonKind::Close,
                ))
                .width(Fill)
                .height(Length::Fixed(TITLE_BAR_HEIGHT))
        };

        #[cfg(target_os = "macos")]
        let title_bar = {
            let mut controls = row![
                Space::new().width(Length::Fixed(MACOS_TRAFFIC_LIGHT_SPACER)),
                drag_region
            ]
            .align_y(Alignment::Center);

            if show_status_toggles {
                controls = controls.push(self.view_chrome_status_toggles());
            }

            controls.width(Fill).height(Length::Fixed(TITLE_BAR_HEIGHT))
        };

        container(title_bar)
            .width(Fill)
            .height(Length::Fixed(TITLE_BAR_HEIGHT))
            .into()
    }

    pub(crate) fn view_time_zone_picker(&self) -> Element<'static, Message> {
        tooltip(
            pick_list(
                crate::app_time::DisplayTimeZone::CHOICES,
                Some(self.display_timezone),
                Message::DisplayTimeZoneChanged,
            )
            .text_size(11)
            .padding([2, 5])
            .width(TIME_ZONE_PICKER_WIDTH),
            text("Time zone for all windows").size(11),
            tooltip::Position::Bottom,
        )
        .into()
    }

    pub(crate) fn view_chrome_status_toggles(&self) -> Element<'static, Message> {
        let toggles = row![
            chrome_toggle_button(
                if self.hide_pnl {
                    PNL_HIDDEN_ICON_SVG
                } else {
                    PNL_VISIBLE_ICON_SVG
                },
                if self.hide_pnl {
                    "Show PnL"
                } else {
                    "Hide PnL"
                },
                self.hide_pnl,
                Message::ToggleHidePnl,
            ),
            chrome_toggle_button(
                if self.market_session_alerts.enabled {
                    MARKET_ALERTS_ON_ICON_SVG
                } else {
                    MARKET_ALERTS_OFF_ICON_SVG
                },
                if self.market_session_alerts.enabled {
                    "Disable market alerts\n5 and 1 min before open and close\nIndependent sound and desktop notifications"
                } else {
                    "Enable market alerts\n5 and 1 min before open and close\nIndependent sound and desktop notifications"
                },
                self.market_session_alerts.enabled,
                Message::ToggleMarketSessionAlerts,
            ),
            chrome_toggle_button(
                if self.sound_enabled {
                    SOUND_ON_ICON_SVG
                } else {
                    SOUND_OFF_ICON_SVG
                },
                if self.sound_enabled {
                    "Mute sound"
                } else {
                    "Enable sound"
                },
                self.sound_enabled,
                Message::ToggleSound,
            ),
            chrome_toggle_button(
                if self.desktop_notifications {
                    NOTIFICATIONS_ON_ICON_SVG
                } else {
                    NOTIFICATIONS_OFF_ICON_SVG
                },
                if self.desktop_notifications {
                    "Disable desktop notifications"
                } else {
                    "Enable desktop notifications"
                },
                self.desktop_notifications,
                Message::ToggleDesktopNotifications,
            )
        ]
        .align_y(Alignment::Center);
        // Native chrome puts these controls beside the account actions. On
        // narrow windows the wrapped action row has room for one column here.
        if !self.custom_window_chrome_active
            && self.main_window_size.is_some_and(|size| size.width < 720.0)
        {
            column![self.view_time_zone_picker(), toggles]
                .align_x(Alignment::End)
                .into()
        } else {
            row![self.view_time_zone_picker(), toggles]
                .width(STATUS_TOGGLES_WIDTH)
                .align_y(Alignment::Center)
                .into()
        }
    }
}
