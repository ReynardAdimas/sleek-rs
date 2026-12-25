//! Stepped slider state and drawing.

use sleek_core::{BorderStyle, Canvas, Event, LinearLayout, Padding, Rect, TextAlign, Theme};

use crate::Label;

const LABEL_WIDTH: u32 = 136;
const VALUE_WIDTH: u32 = 24;
const TRACK_HEIGHT: u32 = 4;
const KNOB_WIDTH: u32 = 4;
const KNOB_HEIGHT: u32 = 12;

/// Application-owned state for a stepped slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SliderState {
    min: u16,
    max: u16,
    step: u16,
    value: u16,
    editing: bool,
    pressed: bool,
}

impl SliderState {
    /// Creates a slider. `min` must not exceed `max`, and `step` must be nonzero.
    #[must_use]
    pub fn new(min: u16, max: u16, step: u16, value: u16) -> Self {
        assert!(min <= max, "slider min must not exceed max");
        assert!(step > 0, "slider step must be nonzero");
        Self {
            min,
            max,
            step,
            value: value.clamp(min, max),
            editing: false,
            pressed: false,
        }
    }

    #[must_use]
    pub const fn value(&self) -> u16 {
        self.value
    }

    #[must_use]
    pub const fn is_editing(&self) -> bool {
        self.editing
    }

    #[must_use]
    pub const fn is_pressed(&self) -> bool {
        self.pressed
    }

    /// Sets and clamps the value, returning whether it changed.
    pub fn set_value(&mut self, value: u16) -> bool {
        let value = value.clamp(self.min, self.max);
        let changed = value != self.value;
        self.value = value;
        changed
    }

    /// Adjusts the value by a signed number of steps.
    pub fn adjust(&mut self, steps: i8) -> bool {
        let next = i32::from(self.value) + i32::from(steps) * i32::from(self.step);
        self.set_value(next.clamp(i32::from(self.min), i32::from(self.max)) as u16)
    }

    /// Handles rotation and select input for the focused slider.
    pub fn handle_event(&mut self, focused: bool, event: Event) -> SliderResponse {
        match event {
            Event::SelectPress if focused && !self.pressed => {
                self.pressed = true;
                SliderResponse {
                    changed: true,
                    ..SliderResponse::default()
                }
            }
            Event::SelectRelease if self.pressed => {
                self.pressed = false;
                if focused {
                    self.editing = !self.editing;
                    SliderResponse {
                        changed: true,
                        value_changed: false,
                        edit_changed: true,
                    }
                } else {
                    SliderResponse {
                        changed: true,
                        ..SliderResponse::default()
                    }
                }
            }
            Event::Rotate(delta) if focused && self.editing => {
                let changed = self.adjust(delta);
                SliderResponse {
                    changed,
                    value_changed: changed,
                    edit_changed: false,
                }
            }
            Event::Back if focused && self.editing => {
                self.editing = false;
                self.pressed = false;
                SliderResponse {
                    changed: true,
                    value_changed: false,
                    edit_changed: true,
                }
            }
            _ => SliderResponse::default(),
        }
    }
}

/// Result of handling one slider input event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SliderResponse {
    pub changed: bool,
    pub value_changed: bool,
    pub edit_changed: bool,
}

/// Visual state for a slider row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderVisualState {
    Normal,
    Focused,
    Pressed,
    Editing,
}

impl SliderVisualState {
    #[must_use]
    pub const fn from_state(focused: bool, state: SliderState) -> Self {
        if state.editing {
            Self::Editing
        } else if focused && state.pressed {
            Self::Pressed
        } else if focused {
            Self::Focused
        } else {
            Self::Normal
        }
    }
}

/// A label, numeric value, track, and knob laid out in one row.
#[derive(Clone, Copy, Debug)]
pub struct Slider<'a> {
    rect: Rect,
    label: &'a str,
    state: SliderState,
    visual: SliderVisualState,
}

impl<'a> Slider<'a> {
    #[must_use]
    pub const fn new(
        rect: Rect,
        label: &'a str,
        state: SliderState,
        visual: SliderVisualState,
    ) -> Self {
        Self {
            rect,
            label,
            state,
            visual,
        }
    }

    pub fn draw(self, canvas: &mut Canvas<'_>, theme: Theme) {
        let (background, border, label_color, value_color) = match self.visual {
            SliderVisualState::Normal => (theme.surface_alt, theme.border, theme.text, theme.text),
            SliderVisualState::Focused => (
                theme.surface_alt,
                BorderStyle::new(theme.accent, 1),
                theme.text,
                theme.accent,
            ),
            SliderVisualState::Pressed | SliderVisualState::Editing => (
                theme.surface_alt,
                BorderStyle::new(theme.accent, 2),
                theme.accent,
                theme.accent,
            ),
        };

        canvas.fill_rect(self.rect, background);
        canvas.stroke_rect(self.rect, border);

        let mut columns = LinearLayout::row(self.rect, Padding::symmetric(4, 0), 4);
        let label_area = columns.next_fixed(LABEL_WIDTH);
        Label::new(
            label_area,
            self.label,
            TextAlign::Left,
            sleek_core::TextStyle::new(theme.font, label_color),
        )
        .draw(canvas);

        let value_area = columns.next_fixed(VALUE_WIDTH);
        let mut value_buffer = [0u8; 5];
        Label::new(
            value_area,
            format_u16(self.state.value, &mut value_buffer),
            TextAlign::Center,
            sleek_core::TextStyle::new(theme.font, value_color),
        )
        .draw(canvas);

        let track_area = columns.next_fill();
        let track = Rect::from_xywh(
            track_area.left(),
            track_area
                .top()
                .saturating_add(track_area.size.height.saturating_sub(TRACK_HEIGHT) as i32 / 2),
            track_area.size.width,
            TRACK_HEIGHT,
        );
        canvas.fill_rect(track, theme.surface);

        let range = self.state.max - self.state.min;
        let fill_width = if range == 0 {
            0
        } else {
            (u64::from(track.size.width) * u64::from(self.state.value - self.state.min)
                / u64::from(range)) as u32
        };
        canvas.fill_rect(
            Rect::from_xywh(track.left(), track.top(), fill_width, track.size.height),
            theme.accent,
        );

        let knob_x = track
            .left()
            .saturating_add(fill_width.min(track.size.width.saturating_sub(KNOB_WIDTH)) as i32);
        let knob = Rect::from_xywh(
            knob_x,
            track_area
                .top()
                .saturating_add(track_area.size.height.saturating_sub(KNOB_HEIGHT) as i32 / 2),
            KNOB_WIDTH,
            KNOB_HEIGHT,
        );
        canvas.fill_rect(knob, value_color);
    }
}

fn format_u16(mut value: u16, buffer: &mut [u8; 5]) -> &str {
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    core::str::from_utf8(&buffer[start..]).unwrap_or("0")
}

#[cfg(test)]
mod tests {
    use super::format_u16;

    #[test]
    fn values_format_without_allocation() {
        let mut buffer = [0; 5];
        assert_eq!(format_u16(0, &mut buffer), "0");
        assert_eq!(format_u16(7, &mut buffer), "7");
        assert_eq!(format_u16(70, &mut buffer), "70");
        assert_eq!(format_u16(100, &mut buffer), "100");
        assert_eq!(format_u16(65535, &mut buffer), "65535");
    }
}
