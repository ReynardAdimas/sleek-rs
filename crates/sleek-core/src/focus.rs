//! Deterministic focus navigation.

/// Focus over a fixed-length sequence of focusable rows.
///
/// The index clamps at both ends and is `None` only when the sequence is empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus {
    len: usize,
    index: usize,
}

impl Focus {
    #[must_use]
    pub const fn new(len: usize) -> Self {
        Self::at(len, 0)
    }

    #[must_use]
    pub const fn at(len: usize, index: usize) -> Self {
        let index = if len == 0 {
            0
        } else if index >= len {
            len - 1
        } else {
            index
        };
        Self { len, index }
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub const fn index(&self) -> Option<usize> {
        if self.len == 0 {
            None
        } else {
            Some(self.index)
        }
    }

    /// Changes the sequence length while preserving focus where possible.
    pub fn set_len(&mut self, len: usize) {
        self.len = len;
        if self.len == 0 {
            self.index = 0;
        } else if self.index >= self.len {
            self.index = self.len - 1;
        }
    }

    /// Moves focus by a signed amount, returning whether the index changed.
    pub fn move_by(&mut self, delta: i32) -> bool {
        if self.len == 0 || delta == 0 {
            return false;
        }

        let last = self.len as i64 - 1;
        let next = (self.index as i64 + i64::from(delta)).clamp(0, last) as usize;
        let changed = next != self.index;
        self.index = next;
        changed
    }
}

impl Default for Focus {
    fn default() -> Self {
        Self::new(0)
    }
}
