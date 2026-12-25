//! Interactive focus and button demonstration.

use sleek_core::{Canvas, Event, Focus, LinearLayout, Padding, Point, Rect, TextAlign, Theme};
use sleek_widgets::{Button, ButtonState, ButtonVisualState};

use crate::profile::PANEL_SIZE;

const INTERACTIVE_BUTTONS: usize = 2;
const LABELS: [&str; 3] = ["APPLY", "RESET", "DISABLED"];

/// Last visible action in the demo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DemoAction {
    #[default]
    Ready,
    Applied,
    Reset,
    Back,
}

impl DemoAction {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "READY",
            Self::Applied => "APPLIED",
            Self::Reset => "RESET",
            Self::Back => "BACK",
        }
    }
}

/// Application-owned state for the button demo.
#[derive(Clone, Copy, Debug)]
pub struct ButtonDemo {
    focus: Focus,
    buttons: [ButtonState; 3],
    last_action: DemoAction,
}

impl ButtonDemo {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            focus: Focus::new(INTERACTIVE_BUTTONS),
            buttons: [
                ButtonState::ENABLED,
                ButtonState::ENABLED,
                ButtonState::DISABLED,
            ],
            last_action: DemoAction::Ready,
        }
    }

    #[must_use]
    pub const fn focus(&self) -> Focus {
        self.focus
    }

    #[must_use]
    pub const fn last_action(&self) -> DemoAction {
        self.last_action
    }

    #[must_use]
    pub fn button_state(&self, index: usize) -> Option<ButtonState> {
        self.buttons.get(index).copied()
    }

    /// Applies one normalized event to focus and all button states.
    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Rotate(delta) => {
                self.focus.move_by(i32::from(delta));
            }
            Event::Back => {
                for button in &mut self.buttons {
                    button.cancel();
                }
                self.last_action = DemoAction::Back;
            }
            Event::SelectPress | Event::SelectRelease => {
                let focused = self.focus.index();
                for (index, button) in self.buttons.iter_mut().enumerate() {
                    let response = button.handle_event(focused == Some(index), event);
                    if response.activated {
                        self.last_action = match index {
                            0 => DemoAction::Applied,
                            1 => DemoAction::Reset,
                            _ => self.last_action,
                        };
                    }
                }
            }
        }
    }

    /// Draws the complete demo in screen coordinates.
    pub fn draw(&self, canvas: &mut Canvas<'_>) {
        let theme = Theme::DARK;
        canvas.clear(theme.background);

        let mut root =
            LinearLayout::column(Rect::new(Point::ZERO, PANEL_SIZE), theme.padding, theme.gap);
        let title = root.next_fixed(24);
        canvas.draw_text_aligned(
            title,
            "BUTTON INPUT",
            TextAlign::Left,
            theme.accent_text_style(),
        );

        for (index, label) in LABELS.iter().copied().enumerate() {
            let rect = root.next_fixed(32);
            let visual = ButtonVisualState::from_state(
                self.focus.index() == Some(index),
                self.buttons[index],
            );
            Button::new(rect, label, visual).draw(canvas, theme);
        }

        let status = root.next_fill();
        let mut status_rows = LinearLayout::column(status, Padding::all(0), 8);
        let status_line = status_rows.next_fixed(16);
        let mut columns = LinearLayout::row(status_line, Padding::all(0), 8);
        let status_label = columns.next_fixed(64);
        canvas.draw_text_aligned(
            status_label,
            "STATUS",
            TextAlign::Left,
            theme.muted_text_style(),
        );
        let status_value = columns.next_fill();
        canvas.draw_text_aligned(
            status_value,
            self.last_action.as_str(),
            TextAlign::Center,
            theme.accent_text_style(),
        );

        let hint = status_rows.next_fill();
        canvas.draw_text_aligned(
            hint,
            "ARROWS MOVE / ENTER SELECT",
            TextAlign::Center,
            theme.muted_text_style(),
        );
    }
}

impl Default for ButtonDemo {
    fn default() -> Self {
        Self::new()
    }
}
