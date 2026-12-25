//! Hardware-independent input events.

/// Normalized events emitted by encoders and buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Signed encoder detents. Positive values move down or increase a value.
    Rotate(i8),
    SelectPress,
    SelectRelease,
    Back,
}
