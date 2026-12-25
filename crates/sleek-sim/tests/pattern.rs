use sleek_core::{BandRenderer, Rgb565};
use sleek_demo::test_pattern::{self, BACKGROUND, BAND_PIXELS, COLOR_BARS};
use sleek_sim::VirtualPanel;

fn render_pattern() -> VirtualPanel {
    let panel = VirtualPanel::new(test_pattern::PANEL_SIZE);
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = BandRenderer::new(panel, &mut band).unwrap();
    renderer.render(test_pattern::draw).unwrap();
    renderer.into_display()
}

#[test]
fn test_pattern_has_deterministic_pixels() {
    let panel = render_pattern();

    for (index, color) in COLOR_BARS.iter().copied().enumerate() {
        assert_eq!(panel.pixel(index as u32 * 30, 0), Some(color));
        assert_eq!(panel.pixel(index as u32 * 30 + 29, 63), Some(color));
    }

    // Nested clipping keeps the yellow band inside the left panel.
    assert_eq!(panel.pixel(23, 100), Some(Rgb565::from_rgb888(24, 48, 96)));
    assert_eq!(panel.pixel(24, 100), Some(Rgb565::YELLOW));
    assert_eq!(panel.pixel(48, 100), Some(Rgb565::MAGENTA));
    assert_eq!(panel.pixel(72, 100), Some(Rgb565::YELLOW));
    assert_eq!(panel.pixel(104, 100), Some(Rgb565::from_rgb888(24, 48, 96)));
    assert_eq!(panel.pixel(48, 148), Some(Rgb565::from_rgb888(24, 48, 96)));

    // Rectangles extending beyond the panel are clipped.
    assert_eq!(panel.pixel(239, 84), Some(Rgb565::CYAN));
    assert_eq!(panel.pixel(136, 100), Some(Rgb565::BLACK));
    assert_eq!(panel.pixel(176, 100), Some(Rgb565::CYAN));
    assert_eq!(panel.pixel(0, 176), Some(Rgb565::RED));
    assert_eq!(panel.pixel(47, 223), Some(Rgb565::RED));
    assert_eq!(panel.pixel(48, 176), Some(BACKGROUND));

    assert_eq!(panel.pixel(0, 224), Some(Rgb565::BLACK));
    assert_eq!(panel.pixel(225, 239), Some(Rgb565::WHITE));
}

#[test]
fn pattern_can_be_written_as_a_headless_snapshot() {
    let panel = render_pattern();
    let image = panel.to_ppm();
    assert!(image.starts_with(b"P6\n240 240\n255\n"));
    assert_eq!(image.len(), b"P6\n240 240\n255\n".len() + 240 * 240 * 3);
}
