//! Focus and scrolling for uniform vertical lists.

use sleek_core::{Focus, Rect};

/// Geometry of a vertical list viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListGeometry {
    viewport: Rect,
    row_height: u32,
    gap: u32,
}

impl ListGeometry {
    #[must_use]
    pub const fn new(viewport: Rect, row_height: u32, gap: u32) -> Self {
        Self {
            viewport,
            row_height,
            gap,
        }
    }

    #[must_use]
    pub const fn viewport(self) -> Rect {
        self.viewport
    }

    #[must_use]
    pub const fn row_height(self) -> u32 {
        self.row_height
    }

    #[must_use]
    pub const fn gap(self) -> u32 {
        self.gap
    }

    #[must_use]
    pub const fn stride(self) -> u32 {
        self.row_height.saturating_add(self.gap)
    }

    #[must_use]
    pub fn content_height(self, len: usize) -> u32 {
        if len == 0 {
            return 0;
        }
        let len = u32::try_from(len).unwrap_or(u32::MAX);
        len.saturating_mul(self.row_height)
            .saturating_add((len - 1).saturating_mul(self.gap))
    }

    #[must_use]
    pub fn max_scroll(self, len: usize) -> u32 {
        self.content_height(len)
            .saturating_sub(self.viewport.size.height)
    }
}

/// Changes produced by list navigation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListChange {
    pub focus_changed: bool,
    pub scroll_changed: bool,
}

/// Application-owned focus and pixel scroll state for a vertical list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListState {
    focus: Focus,
    scroll_y: u32,
}

impl ListState {
    #[must_use]
    pub const fn new(len: usize) -> Self {
        Self {
            focus: Focus::new(len),
            scroll_y: 0,
        }
    }

    #[must_use]
    pub const fn focus(&self) -> Focus {
        self.focus
    }

    #[must_use]
    pub const fn scroll_y(&self) -> u32 {
        self.scroll_y
    }

    /// Changes list length and restores valid focus and scroll positions.
    pub fn set_len(&mut self, len: usize, geometry: ListGeometry) {
        self.focus.set_len(len);
        self.ensure_visible(geometry);
    }

    /// Moves focus and scrolls the minimum amount needed to reveal it.
    pub fn move_by(&mut self, delta: i32, geometry: ListGeometry) -> ListChange {
        let focus_changed = self.focus.move_by(delta);
        let scroll_changed = self.ensure_visible(geometry);
        ListChange {
            focus_changed,
            scroll_changed,
        }
    }

    /// Ensures the focused row is fully visible where the viewport permits.
    pub fn ensure_visible(&mut self, geometry: ListGeometry) -> bool {
        let Some(index) = self.focus.index() else {
            let changed = self.scroll_y != 0;
            self.scroll_y = 0;
            return changed;
        };

        let old_scroll = self.scroll_y;
        let max_scroll = geometry.max_scroll(self.focus.len());
        self.scroll_y = self.scroll_y.min(max_scroll);

        let stride = geometry.stride();
        let row_top = (index as u32).saturating_mul(stride);
        let row_bottom = row_top.saturating_add(geometry.row_height());
        let viewport_bottom = self
            .scroll_y
            .saturating_add(geometry.viewport().size.height);

        if self.scroll_y > row_top {
            self.scroll_y = row_top;
        } else if row_bottom > viewport_bottom {
            self.scroll_y = row_bottom.saturating_sub(geometry.viewport().size.height);
        }
        self.scroll_y = self.scroll_y.min(max_scroll);

        self.scroll_y != old_scroll
    }

    /// Returns a row's screen rectangle, which may extend outside the viewport.
    #[must_use]
    pub fn row_rect(&self, index: usize, geometry: ListGeometry) -> Rect {
        let offset = (index as u32).saturating_mul(geometry.stride());
        let y = i64::from(geometry.viewport().top()) + i64::from(offset) - i64::from(self.scroll_y);
        let y = y.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        Rect::from_xywh(
            geometry.viewport().left(),
            y,
            geometry.viewport().size.width,
            geometry.row_height(),
        )
    }
}
