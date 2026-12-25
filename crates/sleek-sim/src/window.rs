//! Optional desktop window backend.

use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};
use sleek_core::{Event, Size};

use crate::VirtualPanel;

/// Presents a [`VirtualPanel`] in a desktop window.
pub struct SimulatorWindow {
    window: Window,
    buffer: Vec<u32>,
    width: usize,
    height: usize,
}

impl SimulatorWindow {
    /// Opens a window for a panel of `size`, scaled by a minifb scale factor.
    pub fn new(title: &str, size: Size, scale: Scale) -> Result<Self, minifb::Error> {
        let width = size.width as usize;
        let height = size.height as usize;
        let window = Window::new(
            title,
            width,
            height,
            WindowOptions {
                scale,
                ..WindowOptions::default()
            },
        )?;

        Ok(Self {
            window,
            buffer: vec![0; width * height],
            width,
            height,
        })
    }

    /// Converts and presents the current panel contents.
    pub fn present(&mut self, panel: &VirtualPanel) -> Result<(), minifb::Error> {
        debug_assert_eq!(panel.size().width as usize, self.width);
        debug_assert_eq!(panel.size().height as usize, self.height);

        for (destination, source) in self.buffer.iter_mut().zip(panel.pixels()) {
            let (red, green, blue) = source.to_rgb888();
            *destination = (u32::from(red) << 16) | (u32::from(green) << 8) | u32::from(blue);
        }

        self.window
            .update_with_buffer(&self.buffer, self.width, self.height)
    }

    /// Returns normalized encoder/button events since the previous poll.
    pub fn poll_events(&self) -> Vec<Event> {
        let mut events = Vec::new();
        for key in self.window.get_keys_pressed(KeyRepeat::Yes) {
            if let Some(event) = pressed_event(key) {
                events.push(event);
            }
        }
        for key in self.window.get_keys_released() {
            if matches!(key, Key::Enter | Key::Space) {
                events.push(Event::SelectRelease);
            }
        }
        events
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }
}

fn pressed_event(key: Key) -> Option<Event> {
    match key {
        Key::Up | Key::Left => Some(Event::Rotate(-1)),
        Key::Down | Key::Right => Some(Event::Rotate(1)),
        Key::Enter | Key::Space => Some(Event::SelectPress),
        Key::Escape => Some(Event::Back),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_mapping_matches_input_contract() {
        assert_eq!(pressed_event(Key::Up), Some(Event::Rotate(-1)));
        assert_eq!(pressed_event(Key::Left), Some(Event::Rotate(-1)));
        assert_eq!(pressed_event(Key::Down), Some(Event::Rotate(1)));
        assert_eq!(pressed_event(Key::Right), Some(Event::Rotate(1)));
        assert_eq!(pressed_event(Key::Enter), Some(Event::SelectPress));
        assert_eq!(pressed_event(Key::Space), Some(Event::SelectPress));
        assert_eq!(pressed_event(Key::Escape), Some(Event::Back));
        assert_eq!(pressed_event(Key::A), None);
    }
}
