use sleek_core::{BandRenderer, Damage, Display, Point, Rect, RenderError, Rgb565, Size};

#[derive(Debug)]
struct Flush {
    area: Rect,
    stride: usize,
}

#[derive(Debug)]
struct TestDisplay {
    size: Size,
    pixels: Vec<Rgb565>,
    flushes: Vec<Flush>,
    fail: bool,
}

impl TestDisplay {
    fn new(width: u32, height: u32) -> Self {
        Self {
            size: Size::new(width, height),
            pixels: vec![Rgb565::WHITE; (width * height) as usize],
            flushes: Vec::new(),
            fail: false,
        }
    }

    fn pixel(&self, x: u32, y: u32) -> Rgb565 {
        self.pixels[(y * self.size.width + x) as usize]
    }
}

impl Display for TestDisplay {
    type Error = &'static str;

    fn size(&self) -> Size {
        self.size
    }

    fn flush(&mut self, area: Rect, pixels: &[Rgb565], stride: usize) -> Result<(), Self::Error> {
        if self.fail {
            return Err("flush failed");
        }

        assert!(area.origin.x >= 0 && area.origin.y >= 0);
        assert!(area.right() <= self.size.width as i32);
        assert!(area.bottom() <= self.size.height as i32);
        assert!(stride >= area.size.width as usize);
        let required = stride * (area.size.height as usize - 1) + area.size.width as usize;
        assert!(pixels.len() >= required);

        for row in 0..area.size.height as usize {
            for column in 0..area.size.width as usize {
                let source = row * stride + column;
                let x = area.origin.x as u32 + column as u32;
                let y = area.origin.y as u32 + row as u32;
                self.pixels[(y * self.size.width + x) as usize] = pixels[source];
            }
        }
        self.flushes.push(Flush { area, stride });
        Ok(())
    }
}

#[test]
fn final_short_band_is_flushed_correctly() {
    let display = TestDisplay::new(4, 7);
    let mut band = [Rgb565::BLACK; 4 * 3];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();

    renderer
        .render(|canvas| {
            for y in 0..7 {
                let color = if y % 2 == 0 {
                    Rgb565::RED
                } else {
                    Rgb565::BLUE
                };
                canvas.fill_rect(Rect::from_xywh(0, y, 4, 1), color);
            }
        })
        .unwrap();

    let display = renderer.into_display();
    assert_eq!(
        display
            .flushes
            .iter()
            .map(|flush| flush.area)
            .collect::<Vec<_>>(),
        vec![
            Rect::from_xywh(0, 0, 4, 3),
            Rect::from_xywh(0, 3, 4, 3),
            Rect::from_xywh(0, 6, 4, 1),
        ]
    );
    assert!(display.flushes.iter().all(|flush| flush.stride == 4));
    for y in 0..7 {
        let expected = if y % 2 == 0 {
            Rgb565::RED
        } else {
            Rgb565::BLUE
        };
        for x in 0..4 {
            assert_eq!(display.pixel(x, y), expected);
        }
    }
}

#[test]
fn rectangles_are_clipped_to_the_screen_and_bands() {
    let display = TestDisplay::new(8, 8);
    let mut band = [Rgb565::BLACK; 8 * 2];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();

    renderer
        .render(|canvas| {
            canvas.fill_rect(Rect::from_xywh(-2, -3, 6, 8), Rgb565::RED);
            canvas.fill_rect(Rect::from_xywh(6, 6, 4, 4), Rgb565::BLUE);
        })
        .unwrap();

    let display = renderer.into_display();
    for y in 0..8 {
        for x in 0..8 {
            let expected = if x < 4 && y < 5 {
                Rgb565::RED
            } else if x >= 6 && y >= 6 {
                Rgb565::BLUE
            } else {
                Rgb565::BLACK
            };
            assert_eq!(display.pixel(x, y), expected, "pixel ({x}, {y})");
        }
    }
}

#[test]
fn nested_clips_intersect() {
    let display = TestDisplay::new(8, 4);
    let mut band = [Rgb565::BLACK; 8 * 2];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();

    renderer
        .render(|canvas| {
            canvas.with_clip(Rect::from_xywh(2, 1, 5, 3), |outer| {
                outer.fill_rect(Rect::from_xywh(0, 0, 8, 4), Rgb565::RED);
                outer.with_clip(Rect::from_xywh(4, 2, 4, 2), |inner| {
                    inner.fill_rect(Rect::from_xywh(0, 0, 8, 4), Rgb565::BLUE);
                });
            });
        })
        .unwrap();

    let display = renderer.into_display();
    for y in 0..4 {
        for x in 0..8 {
            let expected = if (4..7).contains(&x) && (2..4).contains(&y) {
                Rgb565::BLUE
            } else if (2..7).contains(&x) && (1..4).contains(&y) {
                Rgb565::RED
            } else {
                Rgb565::BLACK
            };
            assert_eq!(display.pixel(x, y), expected, "pixel ({x}, {y})");
        }
    }
}

#[test]
fn untouched_pixels_are_cleared_each_render() {
    let display = TestDisplay::new(2, 2);
    let mut band = [Rgb565::BLACK; 2];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();

    renderer
        .render(|canvas| canvas.fill_rect(Rect::from_xywh(0, 0, 1, 1), Rgb565::GREEN))
        .unwrap();

    let display = renderer.into_display();
    assert_eq!(display.pixel(0, 0), Rgb565::GREEN);
    assert_eq!(display.pixel(1, 0), Rgb565::BLACK);
    assert_eq!(display.pixel(0, 1), Rgb565::BLACK);
    assert_eq!(display.pixel(1, 1), Rgb565::BLACK);
}

#[test]
fn invalid_buffers_are_rejected() {
    let display = TestDisplay::new(4, 4);
    let mut empty = [];
    assert!(matches!(
        BandRenderer::new(display, &mut empty),
        Err(RenderError::InvalidBandBuffer)
    ));

    let display = TestDisplay::new(4, 4);
    let mut misaligned = [Rgb565::BLACK; 5];
    assert!(matches!(
        BandRenderer::new(display, &mut misaligned),
        Err(RenderError::InvalidBandBuffer)
    ));

    let display = TestDisplay::new(0, 4);
    let mut band = [Rgb565::BLACK; 4];
    assert!(matches!(
        BandRenderer::new(display, &mut band),
        Err(RenderError::InvalidDisplaySize)
    ));
}

#[test]
fn display_errors_are_propagated() {
    let mut display = TestDisplay::new(2, 2);
    display.fail = true;
    let mut band = [Rgb565::BLACK; 2];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();
    assert_eq!(
        renderer.render(|canvas| canvas.clear(Rgb565::BLACK)),
        Err(RenderError::Display("flush failed"))
    );
}

#[test]
fn dirty_render_flushes_only_subrectangles_and_preserves_clean_pixels() {
    let display = TestDisplay::new(8, 16);
    let mut band = [Rgb565::BLACK; 8 * 4];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();
    let screen = Rect::from_xywh(0, 0, 8, 16);
    let mut damage = Damage::new(screen);
    damage.add(Rect::from_xywh(1, 2, 3, 2));
    damage.add(Rect::from_xywh(4, 10, 2, 2));

    renderer
        .render_dirty(&damage, |canvas| canvas.clear(Rgb565::RED))
        .unwrap();

    let display = renderer.into_display();
    assert_eq!(
        display
            .flushes
            .iter()
            .map(|flush| (flush.area, flush.stride))
            .collect::<Vec<_>>(),
        vec![
            (Rect::from_xywh(1, 2, 3, 2), 8),
            (Rect::from_xywh(4, 10, 2, 2), 8),
        ]
    );
    for y in 0..16u32 {
        for x in 0..8u32 {
            let dirty = (1..4).contains(&x) && (2..4).contains(&y)
                || (4..6).contains(&x) && (10..12).contains(&y);
            assert_eq!(
                display.pixel(x, y),
                if dirty { Rgb565::RED } else { Rgb565::WHITE },
                "pixel ({x}, {y})"
            );
        }
    }
}

#[test]
fn dirty_render_can_update_multiple_regions_in_one_band() {
    let display = TestDisplay::new(8, 4);
    let mut band = [Rgb565::BLACK; 8 * 4];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();
    let mut damage = Damage::new(Rect::from_xywh(0, 0, 8, 4));
    damage.add(Rect::from_xywh(1, 1, 2, 2));
    damage.add(Rect::from_xywh(5, 1, 2, 2));

    renderer
        .render_dirty(&damage, |canvas| canvas.clear(Rgb565::BLUE))
        .unwrap();

    let display = renderer.into_display();
    assert_eq!(display.flushes.len(), 2);
    assert_eq!(display.pixel(1, 1), Rgb565::BLUE);
    assert_eq!(display.pixel(5, 1), Rgb565::BLUE);
    assert_eq!(display.pixel(3, 1), Rgb565::WHITE);
}

#[test]
fn empty_damage_skips_drawing_and_flushing() {
    let display = TestDisplay::new(2, 2);
    let mut band = [Rgb565::BLACK; 2];
    let mut renderer = BandRenderer::new(display, &mut band).unwrap();
    let damage = Damage::new(Rect::from_xywh(0, 0, 2, 2));
    let mut calls = 0;

    renderer.render_dirty(&damage, |_| calls += 1).unwrap();

    assert_eq!(calls, 0);
    assert!(renderer.into_display().flushes.is_empty());
}

#[test]
fn rect_constructor_accepts_points_and_sizes() {
    let rect = Rect::new(Point::new(1, 2), Size::new(3, 4));
    assert_eq!(rect, Rect::from_xywh(1, 2, 3, 4));
}
