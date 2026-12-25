use sleek_core::Event;
use sleek_widgets::{SliderState, SliderVisualState};

#[test]
fn slider_clamps_initial_and_assigned_values() {
    let mut slider = SliderState::new(0, 100, 5, 120);
    assert_eq!(slider.value(), 100);
    slider.set_value(17);
    assert_eq!(slider.value(), 17);
    slider.set_value(0);
    assert_eq!(slider.value(), 0);
}

#[test]
fn select_toggles_edit_mode_and_rotation_changes_steps() {
    let mut slider = SliderState::new(0, 100, 5, 70);
    slider.handle_event(true, Event::SelectPress);
    assert!(slider.is_pressed());
    assert_eq!(
        SliderVisualState::from_state(true, slider),
        SliderVisualState::Pressed
    );

    let response = slider.handle_event(true, Event::SelectRelease);
    assert!(response.edit_changed);
    assert!(slider.is_editing());
    assert_eq!(
        SliderVisualState::from_state(true, slider),
        SliderVisualState::Editing
    );

    slider.handle_event(true, Event::Rotate(1));
    assert_eq!(slider.value(), 75);
    slider.handle_event(true, Event::Rotate(-20));
    assert_eq!(slider.value(), 0);
    slider.handle_event(true, Event::Rotate(30));
    assert_eq!(slider.value(), 100);

    slider.handle_event(true, Event::SelectPress);
    slider.handle_event(true, Event::SelectRelease);
    assert!(!slider.is_editing());
}

#[test]
fn rotation_outside_edit_mode_does_not_change_value() {
    let mut slider = SliderState::new(0, 100, 5, 50);
    let response = slider.handle_event(true, Event::Rotate(1));
    assert!(!response.changed);
    assert_eq!(slider.value(), 50);
}

#[test]
fn back_exits_edit_mode_and_root_back_is_noop() {
    let mut slider = SliderState::new(0, 100, 5, 50);
    assert!(!slider.handle_event(true, Event::Back).changed);
    slider.handle_event(true, Event::SelectPress);
    slider.handle_event(true, Event::SelectRelease);
    assert!(slider.is_editing());

    let response = slider.handle_event(true, Event::Back);
    assert!(response.edit_changed);
    assert!(!slider.is_editing());
    assert!(!slider.is_pressed());
}

#[test]
fn losing_focus_before_release_does_not_toggle_editing() {
    let mut slider = SliderState::new(0, 100, 5, 50);
    slider.handle_event(true, Event::SelectPress);
    let response = slider.handle_event(false, Event::SelectRelease);
    assert!(response.changed);
    assert!(!response.edit_changed);
    assert!(!slider.is_editing());
    assert!(!slider.is_pressed());
}

#[test]
fn min_max_range_and_step_are_validated() {
    let slider = SliderState::new(20, 20, 1, 20);
    assert_eq!(slider.value(), 20);
}

#[test]
#[should_panic]
fn zero_step_is_rejected() {
    let _ = SliderState::new(0, 100, 0, 50);
}
