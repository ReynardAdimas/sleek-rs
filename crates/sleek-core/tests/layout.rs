use sleek_core::{Direction, LinearLayout, Padding, Rect};

#[test]
fn padding_supports_uniform_symmetric_and_asymmetric_insets() {
    let area = Rect::from_xywh(10, 20, 100, 80);
    assert_eq!(Padding::all(5).inset(area), Rect::from_xywh(15, 25, 90, 70));
    assert_eq!(
        Padding::symmetric(8, 3).inset(area),
        Rect::from_xywh(18, 23, 84, 74)
    );

    let custom = Padding {
        left: 1,
        top: 2,
        right: 3,
        bottom: 4,
    };
    assert_eq!(custom.horizontal_total(), 4);
    assert_eq!(custom.vertical_total(), 6);
    assert_eq!(custom.inset(area), Rect::from_xywh(11, 22, 96, 74));
}

#[test]
fn padding_never_creates_negative_sizes() {
    let area = Rect::from_xywh(10, 20, 4, 6);
    assert_eq!(Padding::all(10).inset(area), Rect::from_xywh(20, 30, 0, 0));
}

#[test]
fn column_allocates_fixed_items_gap_and_fill() {
    let mut layout = LinearLayout::column(Rect::from_xywh(10, 20, 100, 100), Padding::all(10), 4);
    assert_eq!(layout.remaining(), Rect::from_xywh(20, 30, 80, 80));

    assert_eq!(layout.next_fixed(12), Rect::from_xywh(20, 30, 80, 12));
    assert_eq!(layout.next_fixed(20), Rect::from_xywh(20, 46, 80, 20));
    assert_eq!(layout.next_fill(), Rect::from_xywh(20, 70, 80, 40));
    assert!(layout.remaining().is_empty());
    assert!(layout.next_fixed(8).is_empty());
}

#[test]
fn row_allocates_fixed_items_gap_and_fill() {
    let mut layout = LinearLayout::row(Rect::from_xywh(0, 0, 100, 30), Padding::all(0), 5);
    assert_eq!(layout.next_fixed(20), Rect::from_xywh(0, 0, 20, 30));
    assert_eq!(layout.next_fixed(15), Rect::from_xywh(25, 0, 15, 30));
    assert_eq!(layout.next_fill(), Rect::from_xywh(45, 0, 55, 30));
}

#[test]
fn fixed_length_is_clamped_to_remaining_space() {
    let mut layout = LinearLayout::new(
        Direction::Row,
        Rect::from_xywh(0, 0, 10, 10),
        Padding::all(0),
        3,
    );
    assert_eq!(layout.next_fixed(20), Rect::from_xywh(0, 0, 10, 10));
    assert!(layout.remaining().is_empty());
    assert!(layout.next_fill().is_empty());
}

#[test]
fn oversized_padding_makes_following_items_empty() {
    let mut layout = LinearLayout::column(Rect::from_xywh(0, 0, 20, 20), Padding::all(30), 2);
    assert!(layout.next_fixed(5).is_empty());
    assert!(layout.next_fill().is_empty());
}
