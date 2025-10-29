//! BoolButton module for rendering interactive boolean buttons in the UI.
//!
//! This module provides the `BoolButton` widget which displays a single bit/boolean
//! value with interactive visual states (Normal, Selected, Active).

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::Widget;

/// Represents the visual state of a button in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Idle,
    Hovered,
    Pressed,
    Set,
    SetHovered,
    SetPressed,
}

#[derive(Debug, Clone)]
pub struct BoolButton {
    theme: Theme,
    state: ButtonState,
    value: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub text: Color,
    pub background: Color,
    pub highlight: Color,
    pub shadow: Color,
}

pub const BUTTON_THEME: Theme = Theme {
    text: Color::Rgb(175, 175, 175),
    background: Color::Rgb(50, 50, 50),
    highlight: Color::Rgb(75, 75, 75),
    shadow: Color::Rgb(35, 35, 35),
};

pub const SET_BUTTON_THEME: Theme = Theme {
    text: Color::Rgb(200, 200, 200),
    background: Color::Rgb(75, 75, 75),
    highlight: Color::Rgb(100, 100, 100),
    shadow: Color::Rgb(50, 50, 50),
};

impl BoolButton {
    pub fn new() -> Self {
        BoolButton {
            theme: BUTTON_THEME,
            state: ButtonState::Idle,
            value: false,
        }
    }

    pub const fn set_state(mut self, state: ButtonState) -> Self {
        self.state = state;
        self
    }

    pub const fn set_value(mut self, value: bool) -> Self {
        self.value = value;
        self
    }

    const fn colors(&self) -> (Color, Color, Color, Color) {
        let theme = self.theme;
        let set_theme = SET_BUTTON_THEME;
        match self.state {
            ButtonState::Idle => (theme.background, theme.text, theme.shadow, theme.highlight),
            ButtonState::Hovered => (theme.highlight, theme.text, theme.shadow, theme.highlight),
            ButtonState::Pressed => (theme.background, theme.text, theme.shadow, theme.highlight),
            ButtonState::Set => (
                set_theme.background,
                set_theme.text,
                set_theme.highlight,
                set_theme.shadow,
            ),
            ButtonState::SetHovered => (
                set_theme.highlight,
                set_theme.text,
                set_theme.highlight,
                set_theme.shadow,
            ),
            ButtonState::SetPressed => (
                set_theme.background,
                set_theme.text,
                set_theme.highlight,
                set_theme.shadow,
            ),
        }
    }
}

impl Default for BoolButton {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for BoolButton {
    #[expect(clippy::cast_possible_truncation)]
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (background, text, _shadow, _highlight) = self.colors();
        buf.set_style(area, Style::new().bg(background).fg(text));
        let label = if self.value {
            Line::from("1").bold().yellow()
        } else {
            Line::from("0").bold()
        };
        buf.set_line(
            area.x + (area.width.saturating_sub(label.width() as u16)) / 2,
            area.y + (area.height.saturating_sub(1)) / 2,
            &label,
            area.width,
        );
    }
}
