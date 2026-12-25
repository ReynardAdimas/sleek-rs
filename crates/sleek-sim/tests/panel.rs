use sleek_core::{Display, Rect, Rgb565, Size};
use sleek_sim::{PanelError, VirtualPanel};

#[test]
fn flush_copies_rows_using_source_stride() {
    let mut panel = VirtualPanel::new(Size::new(4, 3));
    let pixels = [
        Rgb565::RED,
        Rgb565::GREEN,
        Rgb565::BLACK,
        Rgb565::BLUE,
        Rgb565::WHITE,
        Rgb565::BLACK,
    ];

    panel
        .flush(Rect::from_xywh(1, 1, 2, 2), &pixels, 3)
        .unwrap();

    assert_eq!(panel.pixel(1, 1), Some(Rgb565::RED));
    assert_eq!(panel.pixel(2, 1), Some(Rgb565::GREEN));
    assert_eq!(panel.pixel(1, 2), Some(Rgb565::BLUE));
    assert_eq!(panel.pixel(2, 2), Some(Rgb565::WHITE));
    assert_eq!(panel.pixel(0, 0), Some(Rgb565::BLACK));
}

#[test]
fn flush_validates_bounds_stride_and_length() {
    let mut panel = VirtualPanel::new(Size::new(4, 4));
    let pixels = [Rgb565::RED; 8];

    assert_eq!(
        panel.flush(Rect::from_xywh(-1, 0, 2, 2), &pixels, 2),
        Err(PanelError::OutOfBounds)
    );
    assert_eq!(
        panel.flush(Rect::from_xywh(3, 0, 2, 2), &pixels, 2),
        Err(PanelError::OutOfBounds)
    );
    assert_eq!(
        panel.flush(Rect::from_xywh(0, 0, 2, 2), &pixels, 1),
        Err(PanelError::InvalidStride)
    );
    assert_eq!(
        panel.flush(Rect::from_xywh(0, 0, 2, 2), &pixels[..3], 2),
        Err(PanelError::BufferTooSmall {
            required: 4,
            actual: 3,
        })
    );
}

#[test]
fn ppm_contains_expected_header_and_rgb_data() {
    let mut panel = VirtualPanel::new(Size::new(2, 1));
    panel
        .flush(
            Rect::from_xywh(0, 0, 2, 1),
            &[Rgb565::WHITE, Rgb565::RED],
            2,
        )
        .unwrap();

    let image = panel.to_ppm();
    assert!(image.starts_with(b"P6\n2 1\n255\n"));
    assert_eq!(image.len(), b"P6\n2 1\n255\n".len() + 6);
    assert_eq!(&image[image.len() - 6..], &[255, 255, 255, 255, 0, 0]);
}
