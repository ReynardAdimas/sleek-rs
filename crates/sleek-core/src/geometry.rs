//! Integer geometry used by the renderer and layout code.

/// A point in screen coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const ZERO: Self = Self::new(0, 0);

    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// A width and height in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    pub const ZERO: Self = Self::new(0, 0);

    #[must_use]
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// An axis-aligned rectangle with an exclusive right and bottom edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

impl Rect {
    pub const EMPTY: Self = Self::from_xywh(0, 0, 0, 0);

    #[must_use]
    pub const fn new(origin: Point, size: Size) -> Self {
        Self { origin, size }
    }

    #[must_use]
    pub const fn from_xywh(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self::new(Point::new(x, y), Size::new(width, height))
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.size.is_empty()
    }

    #[must_use]
    pub const fn left(self) -> i32 {
        self.origin.x
    }

    #[must_use]
    pub const fn top(self) -> i32 {
        self.origin.y
    }

    #[must_use]
    pub const fn right(self) -> i32 {
        let width = if self.size.width > i32::MAX as u32 {
            i32::MAX
        } else {
            self.size.width as i32
        };
        self.origin.x.saturating_add(width)
    }

    #[must_use]
    pub const fn bottom(self) -> i32 {
        let height = if self.size.height > i32::MAX as u32 {
            i32::MAX
        } else {
            self.size.height as i32
        };
        self.origin.y.saturating_add(height)
    }

    /// Returns the overlap between two rectangles, or `None` if they do not
    /// overlap with non-zero area.
    #[must_use]
    pub fn intersection(self, other: Self) -> Option<Self> {
        let left = i64::from(self.left()).max(i64::from(other.left()));
        let top = i64::from(self.top()).max(i64::from(other.top()));
        let right = self.right_i64().min(other.right_i64());
        let bottom = self.bottom_i64().min(other.bottom_i64());

        if right <= left || bottom <= top {
            return None;
        }

        let width = u32::try_from(right - left).ok()?;
        let height = u32::try_from(bottom - top).ok()?;

        Some(Self::from_xywh(left as i32, top as i32, width, height))
    }

    #[must_use]
    pub fn contains(self, point: Point) -> bool {
        if self.is_empty() {
            return false;
        }

        let x = i64::from(point.x);
        let y = i64::from(point.y);

        x >= i64::from(self.left())
            && x < self.right_i64()
            && y >= i64::from(self.top())
            && y < self.bottom_i64()
    }

    /// Returns the smallest rectangle containing both inputs.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }

        let left = i64::from(self.left()).min(i64::from(other.left()));
        let top = i64::from(self.top()).min(i64::from(other.top()));
        let right = self.right_i64().max(other.right_i64());
        let bottom = self.bottom_i64().max(other.bottom_i64());
        Self::from_xywh(
            left as i32,
            top as i32,
            u32::try_from(right - left).unwrap_or(u32::MAX),
            u32::try_from(bottom - top).unwrap_or(u32::MAX),
        )
    }

    /// Returns whether rectangles overlap or touch at an edge or corner.
    #[must_use]
    pub fn overlaps_or_touches(self, other: Self) -> bool {
        if self.is_empty() || other.is_empty() {
            return false;
        }

        i64::from(self.left()) <= other.right_i64()
            && i64::from(other.left()) <= self.right_i64()
            && i64::from(self.top()) <= other.bottom_i64()
            && i64::from(other.top()) <= self.bottom_i64()
    }

    const fn right_i64(self) -> i64 {
        self.origin.x as i64 + self.size.width as i64
    }

    const fn bottom_i64(self) -> i64 {
        self.origin.y as i64 + self.size.height as i64
    }
}
