use sleek_core::{BandRenderer, Rect, Rgb565, Theme};
use sleek_demo::{
    profile::{BAND_PIXELS, PANEL_SIZE},
    text_layout,
};
use sleek_sim::VirtualPanel;

fn render_preview() -> VirtualPanel {
    let panel = VirtualPanel::new(PANEL_SIZE);
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = BandRenderer::new(panel, &mut band).unwrap();
    renderer.render(text_layout::draw).unwrap();
    renderer.into_display()
}

fn colored_pixels(panel: &VirtualPanel, area: Rect, color: Rgb565) -> usize {
    let mut count = 0;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if panel.pixel(x as u32, y as u32) == Some(color) {
                count += 1;
            }
        }
    }
    count
}

fn fingerprint(panel: &VirtualPanel) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for pixel in panel.pixels() {
        for byte in pixel.to_be_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    hash
}

#[test]
fn preview_contains_title_labels_values_and_borders() {
    let panel = render_preview();
    let theme = Theme::DARK;

    assert_eq!(panel.pixel(0, 0), Some(theme.background));
    assert_eq!(panel.pixel(12, 44), Some(theme.border.color));
    assert_eq!(panel.pixel(20, 52), Some(theme.surface_alt));
    assert!(colored_pixels(&panel, Rect::from_xywh(12, 12, 216, 24), theme.accent) > 0);
    assert!(colored_pixels(&panel, Rect::from_xywh(28, 52, 104, 24), theme.text) > 0);
    assert!(colored_pixels(&panel, Rect::from_xywh(136, 52, 76, 24), theme.accent) > 0);
}

#[test]
fn preview_matches_golden_snapshot_fingerprint() {
    let panel = render_preview();
    assert_eq!(
        fingerprint(&panel),
        0x0b0f_df27_1b83_9559,
        "snapshot fingerprint changed"
    );
}
