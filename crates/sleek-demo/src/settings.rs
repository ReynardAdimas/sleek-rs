//! Display settings application.

use sleek_core::{Canvas, Damage, Event, LinearLayout, Padding, Point, Rect, TextAlign, Theme};
use sleek_widgets::{
    Button, ButtonState, ButtonVisualState, Label, ListGeometry, ListState, Slider, SliderState,
    SliderVisualState,
};

use crate::profile::PANEL_SIZE;

const TITLE_HEIGHT: u32 = 24;
const HINT_HEIGHT: u32 = 16;
const ROOT_GAP: u32 = 4;
const ROW_HEIGHT: u32 = 28;
const ROW_GAP: u32 = 4;
const ITEM_COUNT: usize = 9;
const RESET_INDEX: usize = 8;

const LABELS: [&str; 8] = [
    "Brightness",
    "Contrast",
    "Saturation",
    "Sharpness",
    "Backlight",
    "Gamma",
    "Tint",
    "Color Temperature",
];
const DEFAULTS: [u16; 8] = [70, 50, 50, 50, 80, 50, 50, 50];

/// Application-owned state for the Display settings screen.
#[derive(Clone, Debug)]
pub struct SettingsApp {
    sliders: [SliderState; 8],
    reset: ButtonState,
    list: ListState,
}

impl SettingsApp {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sliders: DEFAULTS.map(|value| SliderState::new(0, 100, 5, value)),
            reset: ButtonState::ENABLED,
            list: ListState::new(ITEM_COUNT),
        }
    }

    #[must_use]
    pub const fn list_state(&self) -> ListState {
        self.list
    }

    #[must_use]
    pub fn slider(&self, index: usize) -> Option<SliderState> {
        self.sliders.get(index).copied()
    }

    #[must_use]
    pub const fn reset_state(&self) -> ButtonState {
        self.reset
    }

    #[must_use]
    pub fn list_geometry() -> ListGeometry {
        ListGeometry::new(Self::list_viewport(), ROW_HEIGHT, ROW_GAP)
    }

    /// Applies one normalized event and returns the screen regions it changed.
    pub fn handle_event(&mut self, event: Event) -> Damage {
        let screen = Rect::new(Point::ZERO, PANEL_SIZE);
        let geometry = Self::list_geometry();

        match event {
            Event::Rotate(delta) => {
                let focused = self.list.focus().index();
                if focused
                    .is_some_and(|index| index < RESET_INDEX && self.sliders[index].is_editing())
                {
                    let index = focused.expect("checked focused index");
                    let response = self.sliders[index].handle_event(true, event);
                    if response.changed {
                        self.row_damage(index)
                    } else {
                        Damage::new(screen)
                    }
                } else {
                    let old_rect = focused.map(|index| self.list.row_rect(index, geometry));
                    let change = self.list.move_by(i32::from(delta), geometry);
                    if change.scroll_changed {
                        Damage::from_rect(screen, Self::list_viewport())
                    } else if change.focus_changed {
                        let mut damage = Damage::new(screen);
                        if let Some(rect) = old_rect {
                            damage.add(rect);
                        }
                        if let Some(index) = self.list.focus().index() {
                            damage.add(self.list.row_rect(index, geometry));
                        }
                        damage
                    } else {
                        Damage::new(screen)
                    }
                }
            }
            Event::SelectPress | Event::SelectRelease => {
                let focused = self.list.focus().index();
                let mut damage = Damage::new(screen);
                for (index, slider) in self.sliders.iter_mut().enumerate() {
                    let response = slider.handle_event(focused == Some(index), event);
                    if response.changed {
                        damage.add(self.list.row_rect(index, geometry));
                    }
                }
                let response = self.reset.handle_event(focused == Some(RESET_INDEX), event);
                if response.changed {
                    damage.add(self.list.row_rect(RESET_INDEX, geometry));
                }
                if response.activated {
                    for (slider, default) in self.sliders.iter_mut().zip(DEFAULTS) {
                        slider.set_value(default);
                    }
                    damage.add(Self::list_viewport());
                }
                damage
            }
            Event::Back => {
                let focused = self.list.focus().index();
                let mut damage = Damage::new(screen);
                for (index, slider) in self.sliders.iter_mut().enumerate() {
                    let response = slider.handle_event(focused == Some(index), event);
                    if response.changed {
                        damage.add(self.list.row_rect(index, geometry));
                    }
                }
                damage
            }
        }
    }

    fn row_damage(&self, index: usize) -> Damage {
        Damage::from_rect(
            Rect::new(Point::ZERO, PANEL_SIZE),
            self.list.row_rect(index, Self::list_geometry()),
        )
    }

    /// Draws the complete screen, clipping rows to the list viewport.
    pub fn draw(&self, canvas: &mut Canvas<'_>) {
        let theme = Theme::DARK;
        canvas.clear(theme.background);

        let mut root = LinearLayout::column(
            Rect::new(Point::ZERO, PANEL_SIZE),
            Padding::all(8),
            ROOT_GAP,
        );
        let title = root.next_fixed(TITLE_HEIGHT);
        Label::new(title, "DISPLAY", TextAlign::Left, theme.accent_text_style()).draw(canvas);

        let hint = root.next_fixed(HINT_HEIGHT);
        Label::new(
            hint,
            self.hint_text(),
            TextAlign::Left,
            theme.muted_text_style(),
        )
        .draw(canvas);

        let viewport = root.next_fill();
        debug_assert_eq!(viewport, Self::list_viewport());
        let geometry = Self::list_geometry();
        canvas.with_clip(viewport, |clipped| {
            for index in 0..RESET_INDEX {
                let rect = self.list.row_rect(index, geometry);
                if rect.intersection(viewport).is_none() {
                    continue;
                }
                let state = self.sliders[index];
                let visual =
                    SliderVisualState::from_state(self.list.focus().index() == Some(index), state);
                Slider::new(rect, LABELS[index], state, visual).draw(clipped, theme);
            }

            let rect = self.list.row_rect(RESET_INDEX, geometry);
            if rect.intersection(viewport).is_some() {
                let visual = ButtonVisualState::from_state(
                    self.list.focus().index() == Some(RESET_INDEX),
                    self.reset,
                );
                Button::new(rect, "RESET DEFAULTS", visual).draw(clipped, theme);
            }
        });
    }

    fn hint_text(&self) -> &'static str {
        match self.list.focus().index() {
            Some(index) if index < RESET_INDEX && self.sliders[index].is_editing() => {
                "ROTATE VALUE / SELECT DONE"
            }
            Some(RESET_INDEX) => "SELECT RESETS VALUES",
            _ => "ROTATE MOVE / SELECT EDIT",
        }
    }

    fn list_viewport() -> Rect {
        let mut root = LinearLayout::column(
            Rect::new(Point::ZERO, PANEL_SIZE),
            Padding::all(8),
            ROOT_GAP,
        );
        root.next_fixed(TITLE_HEIGHT);
        root.next_fixed(HINT_HEIGHT);
        root.next_fill()
    }
}

impl Default for SettingsApp {
    fn default() -> Self {
        Self::new()
    }
}
