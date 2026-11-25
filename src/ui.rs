// SPDX-License-Identifier: GPL-3.0-only

//! Shared look of the lock screen and the greeter, after the
//! "Cosmic Greeter Lock" design: status buttons in the top-right corner,
//! a large date and clock at the top and the user with a password pill at
//! the bottom, all drawn in white over the wallpaper.

use cosmic::iced::{self, Alignment, Background, Border, Color, Length};
use cosmic::widget::text_input::Appearance as InputAppearance;
use cosmic::{Element, theme, widget};

use crate::common::DialogPage;
use crate::fl;

/// Width of the password pill.
pub const PILL_WIDTH: f32 = 220.0;
/// Corner radius of the password pill, also used for its blur region.
pub const PILL_RADIUS: f32 = 18.0;
const AVATAR_SIZE: f32 = 72.0;

// Sizes of the COSMIC panel at size XS for symbolic icons, from
// cosmic-panel-config's `PanelSize` (icon 16, applet padding 8), with the gap
// measured from the real panel (icon centers 34px apart).
/// Icon size of a panel item.
pub const PANEL_ICON: u16 = 16;
/// Horizontal padding of a panel item.
pub const PANEL_PAD_H: f32 = 8.0;
/// Vertical padding of a panel item.
pub const PANEL_PAD_V: f32 = 8.0;
/// Width of a panel item.
pub const PANEL_ITEM_WIDTH: f32 = 32.0;
/// Gap between panel items.
pub const PANEL_SPACING: f32 = 2.0;
/// Height of the panel.
pub const PANEL_HEIGHT: f32 = 32.0;

/// White at the given opacity: everything is drawn over the wallpaper.
pub fn white(alpha: f32) -> Color {
    Color::from_rgba(1.0, 1.0, 1.0, alpha)
}

fn text_color(alpha: f32) -> theme::Text {
    theme::Text::Color(white(alpha))
}

fn bar_button_style(hovered: bool) -> widget::button::Style {
    let mut style = widget::button::Style::new();
    style.background = hovered.then_some(Background::Color(white(0.12)));
    style.border_radius = (PANEL_HEIGHT / 2.0).into();
    style.icon_color = Some(white(0.92));
    style.text_color = Some(white(0.92));
    style
}

/// Round, transparent button that lights up on hover.
pub fn bar_button_class() -> theme::Button {
    theme::Button::Custom {
        active: Box::new(|_, _| bar_button_style(false)),
        disabled: Box::new(|_| bar_button_style(false)),
        hovered: Box::new(|_, _| bar_button_style(true)),
        pressed: Box::new(|_, _| bar_button_style(true)),
    }
}

/// Clickable panel item: a symbolic icon in a 32×32 button.
pub fn panel_button<'a, M: Clone + 'static>(icon: &'static str, on_press: M) -> Element<'a, M> {
    widget::button::custom(
        widget::icon::from_name(icon)
            .size(PANEL_ICON)
            .symbolic(true),
    )
    .width(Length::Fixed(PANEL_ITEM_WIDTH))
    .height(Length::Fixed(PANEL_HEIGHT))
    .padding([PANEL_PAD_V, PANEL_PAD_H])
    .class(bar_button_class())
    .on_press(on_press)
    .into()
}

/// Tooltip below a top-bar button. Left out while a menu is open, since the
/// menus open below the buttons too and the tooltip would cover them.
pub fn bar_tooltip<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    label: String,
    menu_open: bool,
) -> Element<'a, M> {
    if menu_open {
        content.into()
    } else {
        widget::tooltip(
            content,
            widget::text(label),
            widget::tooltip::Position::Bottom,
        )
        .into()
    }
}

/// Status-only panel item (network, battery), sized like [`panel_button`].
pub fn panel_status<'a, M: 'a>(icon: widget::Icon) -> Element<'a, M> {
    widget::container(icon.size(PANEL_ICON))
        .center_x(Length::Fixed(PANEL_ITEM_WIDTH))
        .center_y(Length::Fixed(PANEL_HEIGHT))
        .class(theme::Container::custom(|_| widget::container::Style {
            icon_color: Some(white(0.92)),
            text_color: Some(white(0.92)),
            ..Default::default()
        }))
        .into()
}

/// Transparent bar along the top edge, items on the right like the panel's
/// end section, without padding.
pub fn panel<'a, M: 'a>(items: Vec<Element<'a, M>>) -> Element<'a, M> {
    widget::container(
        widget::row::with_children(items)
            .spacing(PANEL_SPACING)
            .align_y(Alignment::Center),
    )
        .width(Length::Fill)
        .height(Length::Fixed(PANEL_HEIGHT))
        .align_x(Alignment::End)
        .into()
}

/// Width of an applet popup in the panel.
pub const POPUP_WIDTH: f32 = 360.0;

/// Corner radii of an applet popup: the theme's medium radius.
pub fn popup_radius() -> [f32; 4] {
    theme::active().cosmic().corner_radii.radius_m
}

/// Box of an applet popup, styled like libcosmic's `popup_container` used by
/// the panel: the theme's (frosted, when transparency is on) background,
/// medium corner radius and a divider-colored border.
pub fn popup_container<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
) -> widget::Container<'a, M, cosmic::Theme> {
    widget::container(content)
        .padding([8, 0])
        .width(Length::Fixed(POPUP_WIDTH))
        .class(theme::Container::custom(|theme| {
            let cosmic = theme.cosmic();
            let background = cosmic.background(theme.transparent);
            widget::container::Style {
                icon_color: Some(background.on.into()),
                text_color: Some(background.on.into()),
                background: Some(Background::Color(background.base.into())),
                border: Border {
                    radius: cosmic.corner_radii.radius_m.into(),
                    width: 1.0,
                    color: background.divider.into(),
                },
                ..Default::default()
            }
        }))
}

/// Popup of the power applet without its settings, lock and log out entries:
/// suspend, restart and shut down as large buttons.
pub fn power_menu<'a, M: Clone + 'static>(suspend: M, restart: M, shutdown: M) -> Element<'a, M> {
    let space_m = theme::active().cosmic().spacing.space_m;
    let power_button = |icon: &'static str, on_press: M| {
        widget::button::custom(
            widget::container(
                widget::icon::from_name(icon)
                    .size(40)
                    .symbolic(true)
                    .icon(),
            )
            .width(Length::Fill)
            .center(Length::Fill),
        )
        .on_press(on_press)
        .width(Length::Fill)
        .height(Length::Fixed(76.0))
        .class(theme::Button::Text)
    };

    widget::row::with_capacity(3)
        .push(power_button("system-suspend-symbolic", suspend))
        .push(power_button("system-reboot-symbolic", restart))
        .push(power_button("system-shutdown-symbolic", shutdown))
        .spacing(space_m)
        .padding([0, space_m])
        .into()
}

/// Asks to confirm a restart or shutdown, counting down to it.
pub fn power_dialog<'a, M: Clone + 'static>(
    page: DialogPage,
    confirm: M,
    cancel: M,
) -> Element<'a, M> {
    let (DialogPage::Restart(instant) | DialogPage::Shutdown(instant)) = page;
    let seconds = DialogPage::remaining(instant)
        .unwrap_or_default()
        .as_secs();
    let (icon, title, body, action) = match page {
        DialogPage::Restart(_) => (
            "system-reboot-symbolic",
            fl!("restart-now"),
            fl!("restart-timeout", seconds = seconds),
            fl!("restart"),
        ),
        DialogPage::Shutdown(_) => (
            "system-shutdown-symbolic",
            fl!("shutdown-now"),
            fl!("shutdown-timeout", seconds = seconds),
            fl!("shutdown"),
        ),
    };

    widget::dialog()
        .title(title)
        .icon(widget::icon::from_name(icon).size(64))
        .body(body)
        .primary_action(widget::button::suggested(action).on_press(confirm))
        .secondary_action(widget::button::standard(fl!("cancel")).on_press(cancel))
        .into()
}

/// Drops the day period from a 12-hour time ("9:41 PM" → "9:41"), like the
/// design. Locale-formatted times keep only the part that holds digits.
fn strip_day_period(time: String) -> String {
    let parts: Vec<&str> = time
        .split(|c: char| c.is_whitespace())
        .filter(|part| part.chars().any(|c| c.is_numeric()))
        .collect();
    if parts.is_empty() {
        time
    } else {
        parts.join(" ")
    }
}

/// Large date and time, sized from the screen width like the design's
/// `clamp()` values.
pub fn clock<'a, M: 'a>(
    time: &crate::time::Time,
    military_time: bool,
    screen_width: f32,
) -> Element<'a, M> {
    let date_size = (screen_width * 0.017).clamp(18.0, 30.0);
    let time_size = (screen_width * 0.10).clamp(88.0, 184.0);
    let mut time_str = time.format_time(military_time);
    if !military_time {
        time_str = strip_day_period(time_str);
    }

    widget::column::with_capacity(2)
        .spacing(2)
        .align_x(Alignment::Center)
        .push(
            widget::text(time.format_date())
                .size(date_size)
                .font(cosmic::font::semibold())
                .class(text_color(0.88)),
        )
        .push(
            widget::text(time_str)
                .size(time_size)
                .line_height(1.05)
                .font(cosmic::font::bold())
                .class(text_color(0.9)),
        )
        .into()
}

/// Round user picture, or the first letter of the name on a gradient.
pub fn avatar<'a, M: 'a>(icon: Option<&widget::image::Handle>, name: &str) -> Element<'a, M> {
    if let Some(icon) = icon {
        return widget::image(icon.clone())
            .width(Length::Fixed(AVATAR_SIZE))
            .height(Length::Fixed(AVATAR_SIZE))
            .content_fit(iced::ContentFit::Cover)
            .border_radius(AVATAR_SIZE / 2.0)
            .into();
    }

    let initial = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_default();
    widget::container(
        widget::text(initial)
            .size(30)
            .font(cosmic::font::semibold()),
    )
    .center(Length::Fixed(AVATAR_SIZE))
    .class(theme::Container::custom(|theme| {
        // Accent color of the active theme, like other COSMIC avatars
        let cosmic = theme.cosmic();
        widget::container::Style {
            background: Some(Background::Color(cosmic.accent_color().into())),
            text_color: Some(cosmic.on_accent_color().into()),
            border: Border::default().rounded(AVATAR_SIZE / 2.0),
            ..Default::default()
        }
    }))
    .into()
}

/// User name below the avatar.
pub fn user_name<'a, M: 'a>(name: &str) -> Element<'a, M> {
    widget::text(name.to_string())
        .size(16)
        .font(cosmic::font::semibold())
        .class(text_color(1.0))
        .into()
}

/// Small line of text below the password pill (hint, error, caps lock).
pub fn hint<'a, M: 'a>(message: impl Into<String>) -> Element<'a, M> {
    widget::container(
        widget::text(message.into())
            .size(12.5)
            .font(cosmic::font::Font {
                weight: iced::font::Weight::Medium,
                ..cosmic::font::default()
            })
            .class(text_color(0.75)),
    )
    .height(Length::Fixed(18.0))
    .into()
}

fn pill_appearance(border: Color) -> InputAppearance {
    InputAppearance {
        background: Background::Color(white(0.16)),
        border_radius: PILL_RADIUS.into(),
        border_offset: None,
        border_width: 1.0,
        border_color: border,
        label_color: white(0.9),
        placeholder_color: white(0.55),
        selected_text_color: Color::BLACK,
        icon_color: Some(white(0.85)),
        text_color: Some(Color::WHITE),
        selected_fill: white(0.75),
    }
}

/// Translucent, rounded style of the password pill.
pub fn pill_input_class() -> theme::TextInput {
    theme::TextInput::Custom {
        active: Box::new(|_| pill_appearance(white(0.14))),
        error: Box::new(|_| pill_appearance(Color::from_rgba(1.0, 0.45, 0.45, 0.8))),
        hovered: Box::new(|_| pill_appearance(white(0.24))),
        focused: Box::new(|_| pill_appearance(white(0.4))),
        disabled: Box::new(|_| pill_appearance(white(0.08))),
    }
}

/// Password pill: placeholder from the PAM prompt, and an eye button that
/// shows or hides the value when the prompt is secret.
pub fn password_input<'a, M: Clone + 'static>(
    prompt: &str,
    value: &str,
    hidden: bool,
    on_toggle_hidden: M,
) -> widget::TextInput<'a, M> {
    let placeholder = prompt.trim().trim_end_matches(':').trim().to_string();
    let reveal = widget::button::custom(
        widget::icon::from_name("image-red-eye-symbolic")
            .size(16)
            .symbolic(true),
    )
    .width(Length::Fixed(28.0))
    .height(Length::Fixed(28.0))
    .padding(6)
    .class(theme::Button::Custom {
        active: Box::new(|_, _| {
            let mut style = bar_button_style(false);
            style.border_radius = 14.0.into();
            style
        }),
        disabled: Box::new(|_| bar_button_style(false)),
        hovered: Box::new(|_, _| {
            let mut style = bar_button_style(true);
            style.background = Some(Background::Color(white(0.14)));
            style.border_radius = 14.0.into();
            style
        }),
        pressed: Box::new(|_, _| {
            let mut style = bar_button_style(true);
            style.border_radius = 14.0.into();
            style
        }),
    })
    .on_press(on_toggle_hidden);

    let mut input = widget::text_input(placeholder, value.to_string())
        .style(pill_input_class())
        .width(Length::Fixed(PILL_WIDTH))
        .padding([4.0, 4.0, 4.0, 14.0])
        .size(14)
        .trailing_icon(reveal.into());
    if hidden {
        input = input.password();
    }
    input
}

/// Stacks the full-screen layout: status bar, clock 9% from the top, user
/// block 9% from the bottom.
///
/// The design also darkens the top and bottom edges with a gradient, but that
/// bands visibly: iced does not dither, and the fade spans only a few 8-bit
/// levels over a large area.
pub fn screen<'a, M: 'a>(
    top_bar: Element<'a, M>,
    clock: Element<'a, M>,
    user: Element<'a, M>,
    screen_height: f32,
) -> Element<'a, M> {
    let edge = screen_height * 0.09;
    let bar_space = PANEL_HEIGHT;

    let content = widget::column::with_capacity(6)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .push(top_bar)
        .push(widget::space::vertical().height(Length::Fixed((edge - bar_space).max(0.0))))
        .push(clock)
        .push(widget::space::vertical().height(Length::Fill))
        .push(user)
        .push(widget::space::vertical().height(Length::Fixed(edge)));

    widget::container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .class(theme::Container::custom(|_| widget::container::Style {
            text_color: Some(Color::WHITE),
            icon_color: Some(Color::WHITE),
            ..Default::default()
        }))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_item_matches_xs_panel() {
        assert_eq!(PANEL_ITEM_WIDTH, f32::from(PANEL_ICON) + 2.0 * PANEL_PAD_H);
        assert_eq!(PANEL_HEIGHT, f32::from(PANEL_ICON) + 2.0 * PANEL_PAD_V);
        // Icon centers are 34px apart in a screenshot of the real panel
        assert_eq!(PANEL_ITEM_WIDTH + PANEL_SPACING, 34.0);
    }
}
