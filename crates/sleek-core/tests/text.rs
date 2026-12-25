use sleek_core::{
    BandRenderer, BorderStyle, Canvas, Display, FONT_8X8, Point, Rect, Rgb565, Size, TextAlign,
    TextStyle, Theme,
};

const A_GLYPH: [u8; 8] = [0x0c, 0x1e, 0x33, 0x33, 0x3f, 0x33, 0x33, 0x00];

struct PixelDisplay {
    size: Size,
    pixels: Vec<Rgb565>,
}

impl PixelDisplay {
    fn new(width: u32, height: u32) -> Self {
        Self {
            size: Size::new(width, height),
            pixels: vec![Rgb565::BLACK; (width * height) as usize],
        }
    }

    fn pixel(&self, x: u32, y: u32) -> Rgb565 {
        self.pixels[(y * self.size.width + x) as usize]
    }
}

impl Display for PixelDisplay {
    type Error = core::convert::Infallible;

    fn size(&self) -> Size {
        self.size
    }

    fn flush(&mut self, area: Rect, pixels: &[Rgb565], stride: usize) -> Result<(), Self::Error> {
        for row in 0..area.size.height as usize {
            let destination = ((area.origin.y as usize + row) * self.size.width as usize)
                + area.origin.x as usize;
            let source = row * stride;
            self.pixels[destination..destination + area.size.width as usize]
                .copy_from_slice(&pixels[source..source + area.size.width as usize]);
        }
        Ok(())
    }
}

fn render(
    width: u32,
    height: u32,
    band_height: usize,
    draw: impl FnMut(&mut Canvas<'_>),
) -> PixelDisplay {
    let display = PixelDisplay::new(width, height);
    let mut band = vec![Rgb565::BLACK; width as usize * band_height];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();
    renderer.render(draw).unwrap();
    renderer.into_display()
}

#[test]
fn font_measures_single_lines_and_fallbacks() {
    let font = &FONT_8X8;
    assert_eq!(font.measure(""), Size::new(0, 0));
    assert_eq!(font.measure("ABC"), Size::new(24, 8));
    assert_eq!(font.measure("é"), Size::new(8, 8));
    assert_eq!(font.glyph('é'), font.glyph('?'));
    assert_eq!(font.line_height(), 8);
}

#[test]
fn text_alignment_returns_expected_unclipped_bounds() {
    let style = TextStyle::default();
    let display = render(20, 12, 3, |canvas| {
        assert_eq!(
            canvas.draw_text_aligned(Rect::from_xywh(0, 0, 20, 12), "A", TextAlign::Center, style,),
            Rect::from_xywh(6, 2, 8, 8)
        );
    });
    assert_eq!(display.pixel(8, 2), Rgb565::WHITE);

    let display = render(4, 8, 2, |canvas| {
        assert_eq!(
            canvas.draw_text_aligned(Rect::from_xywh(0, 0, 4, 8), "A", TextAlign::Center, style,),
            Rect::from_xywh(0, 0, 8, 8)
        );
    });
    assert_eq!(display.pixel(2, 0), Rgb565::WHITE);
}

#[test]
fn glyph_pixels_cross_band_boundaries() {
    let display = render(16, 16, 3, |canvas| {
        canvas.draw_text(Point::new(0, 4), "A", TextStyle::default());
    });

    for y in 0..16u8 {
        for x in 0..16u8 {
            let expected = if (4..12).contains(&y) && x < 8 {
                let row = A_GLYPH[(y - 4) as usize];
                if row & (1 << x) != 0 {
                    Rgb565::WHITE
                } else {
                    Rgb565::BLACK
                }
            } else {
                Rgb565::BLACK
            };
            assert_eq!(
                display.pixel(u32::from(x), u32::from(y)),
                expected,
                "pixel ({x}, {y})"
            );
        }
    }
}

#[test]
fn text_clips_to_negative_origins_and_nested_clips() {
    let display = render(8, 8, 2, |canvas| {
        canvas.draw_text(Point::new(-2, 0), "A", TextStyle::default());
    });
    for y in 0..8u8 {
        for x in 0..8u8 {
            let source_x = x + 2;
            let expected = if source_x < 8 && A_GLYPH[y as usize] & (1 << source_x) != 0 {
                Rgb565::WHITE
            } else {
                Rgb565::BLACK
            };
            assert_eq!(display.pixel(u32::from(x), u32::from(y)), expected);
        }
    }

    let display = render(8, 8, 3, |canvas| {
        canvas.with_clip(Rect::from_xywh(2, 0, 3, 8), |clipped| {
            clipped.draw_text(Point::new(0, 0), "A", TextStyle::default());
        });
    });
    for y in 0..8u8 {
        for x in 0..8u8 {
            let expected = if (2..5).contains(&x) && A_GLYPH[y as usize] & (1 << x) != 0 {
                Rgb565::WHITE
            } else {
                Rgb565::BLACK
            };
            assert_eq!(display.pixel(u32::from(x), u32::from(y)), expected);
        }
    }
}

#[test]
fn border_and_theme_data_work_across_bands() {
    let display = render(8, 8, 3, |canvas| {
        canvas.stroke_rect(
            Rect::from_xywh(1, 1, 6, 6),
            BorderStyle::new(Rgb565::RED, 1),
        );
    });
    for y in 0..8u32 {
        for x in 0..8u32 {
            let on_border = (1..7).contains(&x)
                && (1..7).contains(&y)
                && (x == 1 || x == 6 || y == 1 || y == 6);
            assert_eq!(
                display.pixel(x, y),
                if on_border {
                    Rgb565::RED
                } else {
                    Rgb565::BLACK
                }
            );
        }
    }

    fn assert_copy<T: Copy>() {}
    assert_copy::<Theme>();
    assert_copy::<TextStyle>();
    assert_copy::<BorderStyle>();
    assert_eq!(Theme::DARK.text_style().color, Theme::DARK.text);
    assert_eq!(Theme::DARK.accent_text_style().color, Theme::DARK.accent);
}
