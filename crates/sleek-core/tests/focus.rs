use sleek_core::Focus;

#[test]
fn empty_focus_has_no_index_and_never_changes() {
    let mut focus = Focus::new(0);
    assert!(focus.is_empty());
    assert_eq!(focus.index(), None);
    assert!(!focus.move_by(1));
    assert!(!focus.move_by(-1));
}

#[test]
fn focus_moves_and_clamps_at_both_ends() {
    let mut focus = Focus::new(3);
    assert_eq!(focus.index(), Some(0));
    assert!(!focus.move_by(-1));
    assert!(focus.move_by(1));
    assert_eq!(focus.index(), Some(1));
    assert!(focus.move_by(1));
    assert_eq!(focus.index(), Some(2));
    assert!(!focus.move_by(1));
    assert!(focus.move_by(-5));
    assert_eq!(focus.index(), Some(0));
    assert!(!focus.move_by(0));
}

#[test]
fn multi_detent_rotation_applies_the_whole_delta() {
    let mut focus = Focus::new(5);
    assert!(focus.move_by(3));
    assert_eq!(focus.index(), Some(3));
    assert!(focus.move_by(3));
    assert_eq!(focus.index(), Some(4));
}

#[test]
fn shrinking_and_growing_preserves_a_valid_index() {
    let mut focus = Focus::at(4, 3);
    focus.set_len(2);
    assert_eq!(focus.index(), Some(1));
    focus.set_len(5);
    assert_eq!(focus.index(), Some(1));
    focus.set_len(0);
    assert_eq!(focus.index(), None);
    focus.set_len(2);
    assert_eq!(focus.index(), Some(0));
}
