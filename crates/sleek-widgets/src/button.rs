//! Button interaction state and drawing.

use sleek_core::{BorderStyle, Canvas, Event, Rect, TextAlign, Theme};

use crate::Label;

/// Application-owned interaction state for a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonState {
    pressed: bool,
    disabled: bool,
}

impl ButtonState {
    pub const ENABLED: Self = Self {
        pressed: false,
        disabled: false,
    };
    pub const DISABLED: Self = Self {
        pressed: false,
        disabled: true,
    };

    #[must_use]
    pub const fn is_pressed(self) -> bool {
        self.pressed
    }

    #[must_use]
    pub const fn is_disabled(self) -> bool {
        self.disabled
    }

    /// Enables or disables the button. Disabling cancels any active press.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.pressed = false;
        }
    }

    /// Cancels an active press without activating, returning whether it changed.
    pub fn cancel(&mut self) -> bool {
        let changed = self.pressed;
        self.pressed = false;
        changed
    }

    /// Handles select input for a button whose current focus is `focused`.
    pub fn handle_event(&mut self, focused: bool, event: Event) -> ButtonResponse {
        if self.disabled {
            return ButtonResponse::default();
        }

        match event {
            Event::SelectPress if focused && !self.pressed => {
                self.pressed = true;
                ButtonResponse {
                    activated: false,
                    changed: true,
                }
            }
            Event::SelectRelease if self.pressed => {
                self.pressed = false;
                ButtonResponse {
                    activated: focused,
                    changed: true,
                }
            }
            _ => ButtonResponse::default(),
        }
    }
}

/// Result of handling one button input event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonResponse {
    pub activated: bool,
    pub changed: bool,
}

/// Visual state used to draw a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVisualState {
    Normal,
    Focused,
    Pressed,
    Disabled,
}

impl ButtonVisualState {
    #[must_use]
    pub const fn from_state(focused: bool, state: ButtonState) -> Self {
        if state.disabled {
            Self::Disabled
        } else if focused && state.pressed {
            Self::Pressed
        } else if focused {
            Self::Focused
        } else {
            Self::Normal
        }
    }
}

/// A themed, single-line button.
#[derive(Clone, Copy, Debug)]
pub struct Button<'a> {
    rect: Rect,
    label: &'a str,
    state: ButtonVisualState,
}

impl<'a> Button<'a> {
    #[must_use]
    pub const fn new(rect: Rect, label: &'a str, state: ButtonVisualState) -> Self {
        Self { rect, label, state }
    }

    pub fn draw(self, canvas: &mut Canvas<'_>, theme: Theme) {
        let (background, border, text) = match self.state {
            ButtonVisualState::Normal => (theme.surface_alt, theme.border, theme.text),
            ButtonVisualState::Focused => (
                theme.surface_alt,
                BorderStyle::new(theme.accent, 2),
                theme.text,
            ),
            ButtonVisualState::Pressed => (
                theme.accent,
                BorderStyle::new(theme.accent, 2),
                theme.background,
            ),
            ButtonVisualState::Disabled => (
                theme.surface,
                BorderStyle::new(theme.muted_text, 1),
                theme.muted_text,
            ),
        };

        canvas.fill_rect(self.rect, background);
        canvas.stroke_rect(self.rect, border);
        Label::new(
            self.rect,
            self.label,
            TextAlign::Center,
            sleek_core::TextStyle::new(theme.font, text),
        )
        .draw(canvas);
    }
}
