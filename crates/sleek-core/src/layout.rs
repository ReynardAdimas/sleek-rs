//! Small integer row and column layout helpers.

use crate::Rect;

/// Padding around a rectangle's four edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Padding {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl Padding {
    #[must_use]
    pub const fn all(value: u32) -> Self {
        Self {
            left: value,
            top: value,
            right: value,
            bottom: value,
        }
    }

    #[must_use]
    pub const fn symmetric(horizontal: u32, vertical: u32) -> Self {
        Self {
            left: horizontal,
            top: vertical,
            right: horizontal,
            bottom: vertical,
        }
    }

    #[must_use]
    pub const fn horizontal_total(self) -> u32 {
        self.left.saturating_add(self.right)
    }

    #[must_use]
    pub const fn vertical_total(self) -> u32 {
        self.top.saturating_add(self.bottom)
    }

    /// Shrinks a rectangle by this padding without allowing negative sizes.
    #[must_use]
    pub fn inset(self, rect: Rect) -> Rect {
        Rect::from_xywh(
            rect.left()
                .saturating_add(i32::try_from(self.left).unwrap_or(i32::MAX)),
            rect.top()
                .saturating_add(i32::try_from(self.top).unwrap_or(i32::MAX)),
            rect.size.width.saturating_sub(self.horizontal_total()),
            rect.size.height.saturating_sub(self.vertical_total()),
        )
    }
}

/// Direction of a linear layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Row,
    Column,
}

/// A cursor-based row or column layout.
///
/// Fixed items consume their requested main-axis length, clamped to the space
/// left. A fill item consumes all remaining space. The cross axis always fills
/// the available content rectangle.
#[derive(Clone, Copy, Debug)]
pub struct LinearLayout {
    direction: Direction,
    remaining: Rect,
    gap: u32,
}

impl LinearLayout {
    #[must_use]
    pub fn new(direction: Direction, area: Rect, padding: Padding, gap: u32) -> Self {
        Self {
            direction,
            remaining: padding.inset(area),
            gap,
        }
    }

    #[must_use]
    pub fn row(area: Rect, padding: Padding, gap: u32) -> Self {
        Self::new(Direction::Row, area, padding, gap)
    }

    #[must_use]
    pub fn column(area: Rect, padding: Padding, gap: u32) -> Self {
        Self::new(Direction::Column, area, padding, gap)
    }

    #[must_use]
    pub const fn remaining(&self) -> Rect {
        self.remaining
    }

    /// Allocates the next fixed-size item and advances by the item plus gap.
    pub fn next_fixed(&mut self, length: u32) -> Rect {
        let remaining = self.remaining;
        let allocated = match self.direction {
            Direction::Row => length.min(remaining.size.width),
            Direction::Column => length.min(remaining.size.height),
        };
        let item = match self.direction {
            Direction::Row => Rect::from_xywh(
                remaining.left(),
                remaining.top(),
                allocated,
                remaining.size.height,
            ),
            Direction::Column => Rect::from_xywh(
                remaining.left(),
                remaining.top(),
                remaining.size.width,
                allocated,
            ),
        };

        let advance = allocated.saturating_add(self.gap);
        let advance_i32 = i32::try_from(advance).unwrap_or(i32::MAX);
        self.remaining = match self.direction {
            Direction::Row => Rect::from_xywh(
                remaining.left().saturating_add(advance_i32),
                remaining.top(),
                remaining.size.width.saturating_sub(advance),
                remaining.size.height,
            ),
            Direction::Column => Rect::from_xywh(
                remaining.left(),
                remaining.top().saturating_add(advance_i32),
                remaining.size.width,
                remaining.size.height.saturating_sub(advance),
            ),
        };

        item
    }

    /// Allocates all remaining space. Later items have zero main-axis size.
    pub fn next_fill(&mut self) -> Rect {
        let item = self.remaining;
        self.remaining = Rect::from_xywh(item.left(), item.top(), 0, 0);
        item
    }
}
