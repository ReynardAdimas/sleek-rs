use sleek_core::{Point, Rect, Size};

#[test]
fn rectangle_edges_are_exclusive() {
    let rect = Rect::from_xywh(-2, 3, 5, 7);
    assert_eq!(rect.left(), -2);
    assert_eq!(rect.right(), 3);
    assert_eq!(rect.top(), 3);
    assert_eq!(rect.bottom(), 10);
    assert!(rect.contains(Point::new(-2, 3)));
    assert!(rect.contains(Point::new(2, 9)));
    assert!(!rect.contains(Point::new(3, 9)));
    assert!(!rect.contains(Point::new(2, 10)));
}

#[test]
fn intersection_clips_negative_origins() {
    let screen = Rect::from_xywh(0, 0, 8, 8);
    let rect = Rect::from_xywh(-3, -2, 6, 5);
    assert_eq!(rect.intersection(screen), Some(Rect::from_xywh(0, 0, 3, 3)));
}

#[test]
fn disjoint_and_empty_intersections_are_none() {
    let a = Rect::from_xywh(0, 0, 2, 2);
    assert_eq!(a.intersection(Rect::from_xywh(2, 0, 2, 2)), None);
    assert_eq!(a.intersection(Rect::EMPTY), None);
}

#[test]
fn extreme_coordinates_do_not_overflow() {
    let rect = Rect::new(
        Point::new(i32::MAX, i32::MAX),
        Size::new(u32::MAX, u32::MAX),
    );
    assert_eq!(rect.right(), i32::MAX);
    assert_eq!(rect.bottom(), i32::MAX);
    assert!(rect.contains(Point::new(i32::MAX, i32::MAX)));
    assert_eq!(
        rect.intersection(Rect::from_xywh(i32::MAX, i32::MAX, 1, 1)),
        Some(Rect::from_xywh(i32::MAX, i32::MAX, 1, 1))
    );
}
