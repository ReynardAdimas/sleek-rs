use sleek_core::{DAMAGE_CAPACITY, Damage, Rect};

fn screen() -> Rect {
    Rect::from_xywh(0, 0, 100, 100)
}

#[test]
fn offscreen_and_empty_rectangles_are_ignored() {
    let mut damage = Damage::new(screen());
    damage.add(Rect::from_xywh(-20, 0, 10, 10));
    damage.add(Rect::EMPTY);
    assert!(damage.is_empty());

    damage.add(Rect::from_xywh(-5, -5, 10, 10));
    assert_eq!(damage.rects(), &[Rect::from_xywh(0, 0, 5, 5)]);
}

#[test]
fn overlapping_and_touching_rectangles_merge() {
    let mut damage = Damage::new(screen());
    damage.add(Rect::from_xywh(10, 10, 20, 20));
    damage.add(Rect::from_xywh(20, 20, 20, 20));
    damage.add(Rect::from_xywh(40, 10, 10, 20));

    assert_eq!(damage.len(), 1);
    assert_eq!(damage.rects(), &[Rect::from_xywh(10, 10, 40, 30)]);
}

#[test]
fn disjoint_rectangles_keep_their_separate_regions() {
    let mut damage = Damage::new(screen());
    damage.add(Rect::from_xywh(0, 0, 10, 10));
    damage.add(Rect::from_xywh(20, 20, 10, 10));
    assert_eq!(
        damage.rects(),
        &[
            Rect::from_xywh(0, 0, 10, 10),
            Rect::from_xywh(20, 20, 10, 10)
        ]
    );
}

#[test]
fn capacity_overflow_collapses_to_a_conservative_bounding_rect() {
    let mut damage = Damage::new(screen());
    for index in 0..=DAMAGE_CAPACITY {
        damage.add(Rect::from_xywh(index as i32 * 10, 0, 2, 2));
    }

    assert_eq!(damage.len(), 1);
    let bounding = damage.rects()[0];
    assert_eq!(bounding.left(), 0);
    assert_eq!(bounding.right(), (DAMAGE_CAPACITY * 10 + 2) as i32);
}

#[test]
fn full_damage_contains_the_screen() {
    let damage = Damage::full(screen());
    assert_eq!(damage.rects(), &[screen()]);
}
