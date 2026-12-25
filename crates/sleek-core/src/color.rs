//! RGB565 pixel colors.

/// A 16-bit RGB color with 5 red, 6 green, and 5 blue bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rgb565(pub u16);

impl Rgb565 {
    pub const BLACK: Self = Self::new(0x0000);
    pub const WHITE: Self = Self::new(0xffff);
    pub const RED: Self = Self::new(0xf800);
    pub const GREEN: Self = Self::new(0x07e0);
    pub const BLUE: Self = Self::new(0x001f);
    pub const YELLOW: Self = Self::new(0xffe0);
    pub const CYAN: Self = Self::new(0x07ff);
    pub const MAGENTA: Self = Self::new(0xf81f);

    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    /// Converts 8-bit channels to RGB565, discarding the low channel bits.
    #[must_use]
    pub const fn from_rgb888(red: u8, green: u8, blue: u8) -> Self {
        let red = (red as u16 >> 3) << 11;
        let green = (green as u16 >> 2) << 5;
        let blue = blue as u16 >> 3;
        Self(red | green | blue)
    }

    /// Expands RGB565 channels to 8 bits using bit replication.
    #[must_use]
    pub const fn to_rgb888(self) -> (u8, u8, u8) {
        let red = (self.0 >> 11) & 0x1f;
        let green = (self.0 >> 5) & 0x3f;
        let blue = self.0 & 0x1f;

        (
            ((red << 3) | (red >> 2)) as u8,
            ((green << 2) | (green >> 4)) as u8,
            ((blue << 3) | (blue >> 2)) as u8,
        )
    }

    #[must_use]
    pub const fn from_be_bytes(bytes: [u8; 2]) -> Self {
        Self(u16::from_be_bytes(bytes))
    }

    #[must_use]
    pub const fn to_be_bytes(self) -> [u8; 2] {
        self.0.to_be_bytes()
    }
}
