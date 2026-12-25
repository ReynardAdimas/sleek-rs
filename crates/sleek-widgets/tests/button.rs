use sleek_core::Event;
use sleek_widgets::{ButtonState, ButtonVisualState};

#[test]
fn focused_button_activates_exactly_once_on_release() {
    let mut state = ButtonState::ENABLED;
    let press = state.handle_event(true, Event::SelectPress);
    assert!(press.changed);
    assert!(!press.activated);
    assert!(state.is_pressed());
    assert_eq!(
        ButtonVisualState::from_state(true, state),
        ButtonVisualState::Pressed
    );

    let release = state.handle_event(true, Event::SelectRelease);
    assert!(release.changed);
    assert!(release.activated);
    assert!(!state.is_pressed());
    assert_eq!(
        ButtonVisualState::from_state(true, state),
        ButtonVisualState::Focused
    );

    let second_release = state.handle_event(true, Event::SelectRelease);
    assert!(!second_release.changed);
    assert!(!second_release.activated);
}

#[test]
fn unfocused_press_does_not_start_or_activate() {
    let mut state = ButtonState::ENABLED;
    assert!(!state.handle_event(false, Event::SelectPress).changed);
    assert!(!state.handle_event(false, Event::SelectRelease).activated);
    assert!(!state.is_pressed());
}

#[test]
fn losing_focus_before_release_cancels_activation() {
    let mut state = ButtonState::ENABLED;
    state.handle_event(true, Event::SelectPress);
    let release = state.handle_event(false, Event::SelectRelease);
    assert!(release.changed);
    assert!(!release.activated);
    assert!(!state.is_pressed());
    assert!(!state.handle_event(true, Event::SelectRelease).activated);
}

#[test]
fn disabled_button_never_responds() {
    let mut state = ButtonState::DISABLED;
    assert!(!state.handle_event(true, Event::SelectPress).changed);
    assert!(!state.handle_event(true, Event::SelectRelease).activated);
    assert_eq!(
        ButtonVisualState::from_state(true, state),
        ButtonVisualState::Disabled
    );
}

#[test]
fn disabling_and_canceling_clear_pressed_state() {
    let mut state = ButtonState::ENABLED;
    state.handle_event(true, Event::SelectPress);
    state.set_disabled(true);
    assert!(!state.is_pressed());
    assert!(state.is_disabled());

    state.set_disabled(false);
    state.handle_event(true, Event::SelectPress);
    assert!(state.cancel());
    assert!(!state.cancel());
    assert!(!state.is_pressed());
}
