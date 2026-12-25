use sleek_core::Rect;
use sleek_widgets::{ListGeometry, ListState};

fn geometry() -> ListGeometry {
    ListGeometry::new(Rect::from_xywh(10, 20, 100, 64), 28, 4)
}

#[test]
fn content_height_and_row_rectangles_include_gaps() {
    let geometry = geometry();
    assert_eq!(geometry.content_height(9), 284);
    assert_eq!(geometry.max_scroll(9), 220);

    let list = ListState::new(9);
    assert_eq!(list.row_rect(0, geometry), Rect::from_xywh(10, 20, 100, 28));
    assert_eq!(list.row_rect(2, geometry), Rect::from_xywh(10, 84, 100, 28));
}

#[test]
fn focus_scrolls_only_when_needed() {
    let geometry = geometry();
    let mut list = ListState::new(9);

    assert!(!list.move_by(1, geometry).scroll_changed);
    assert_eq!(list.focus().index(), Some(1));
    assert_eq!(list.scroll_y(), 0);

    let change = list.move_by(1, geometry);
    assert!(change.focus_changed);
    assert!(change.scroll_changed);
    assert_eq!(list.focus().index(), Some(2));
    assert_eq!(list.scroll_y(), 28);

    list.move_by(1, geometry);
    assert_eq!(list.focus().index(), Some(3));
    assert_eq!(list.scroll_y(), 60);

    list.move_by(-3, geometry);
    assert_eq!(list.focus().index(), Some(0));
    assert_eq!(list.scroll_y(), 0);
}

#[test]
fn last_row_scrolls_to_the_content_limit() {
    let geometry = geometry();
    let mut list = ListState::new(9);
    list.move_by(8, geometry);

    assert_eq!(list.focus().index(), Some(8));
    assert_eq!(list.scroll_y(), 220);
    assert_eq!(list.row_rect(8, geometry), Rect::from_xywh(10, 56, 100, 28));

    let change = list.move_by(1, geometry);
    assert!(!change.focus_changed);
    assert!(!change.scroll_changed);
}

#[test]
fn shrinking_list_restores_valid_focus_and_scroll() {
    let geometry = geometry();
    let mut list = ListState::new(9);
    list.move_by(8, geometry);
    list.set_len(2, geometry);

    assert_eq!(list.focus().index(), Some(1));
    assert_eq!(list.scroll_y(), 0);

    list.set_len(0, geometry);
    assert_eq!(list.focus().index(), None);
    assert_eq!(list.scroll_y(), 0);

    let mut list = ListState::new(9);
    list.move_by(8, geometry);
    assert_eq!(list.scroll_y(), 220);
    list.set_len(0, geometry);
    assert_eq!(list.scroll_y(), 0);
}
