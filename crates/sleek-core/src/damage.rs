//! Fixed-capacity dirty-region tracking.

use crate::Rect;

pub const DAMAGE_CAPACITY: usize = 8;

/// A conservative set of screen rectangles that need redrawing.
///
/// Overlapping or touching rectangles are merged. If capacity is exhausted,
/// the set collapses to one bounding rectangle rather than allocating.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Damage {
    screen: Rect,
    rects: [Rect; DAMAGE_CAPACITY],
    len: usize,
}

impl Damage {
    #[must_use]
    pub const fn new(screen: Rect) -> Self {
        Self {
            screen,
            rects: [Rect::EMPTY; DAMAGE_CAPACITY],
            len: 0,
        }
    }

    #[must_use]
    pub const fn full(screen: Rect) -> Self {
        let mut damage = Self::new(screen);
        damage.rects[0] = screen;
        damage.len = 1;
        damage
    }

    #[must_use]
    pub fn from_rect(screen: Rect, rect: Rect) -> Self {
        let mut damage = Self::new(screen);
        damage.add(rect);
        damage
    }

    #[must_use]
    pub const fn screen(&self) -> Rect {
        self.screen
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn rects(&self) -> &[Rect] {
        &self.rects[..self.len]
    }

    /// Adds a rectangle clipped to the screen, merging where possible.
    pub fn add(&mut self, rect: Rect) {
        let Some(mut rect) = rect.intersection(self.screen) else {
            return;
        };

        let mut index = 0;
        while index < self.len {
            if self.rects[index].overlaps_or_touches(rect) {
                rect = self.rects[index].union(rect);
                self.remove(index);
                index = 0;
            } else {
                index += 1;
            }
        }

        if self.len < DAMAGE_CAPACITY {
            self.rects[self.len] = rect;
            self.len += 1;
            return;
        }

        let mut bounding = rect;
        for existing in &self.rects[..self.len] {
            bounding = bounding.union(*existing);
        }
        self.rects[0] = bounding;
        self.len = 1;
    }

    pub fn extend(&mut self, other: &Self) {
        for rect in other.rects() {
            self.add(*rect);
        }
    }

    fn remove(&mut self, index: usize) {
        for current in index..self.len - 1 {
            self.rects[current] = self.rects[current + 1];
        }
        self.len -= 1;
        self.rects[self.len] = Rect::EMPTY;
    }
}
