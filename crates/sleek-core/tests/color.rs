use sleek_core::Rgb565;

#[test]
fn primary_colors_have_expected_values() {
    assert_eq!(Rgb565::from_rgb888(255, 0, 0), Rgb565::RED);
    assert_eq!(Rgb565::from_rgb888(0, 255, 0), Rgb565::GREEN);
    assert_eq!(Rgb565::from_rgb888(0, 0, 255), Rgb565::BLUE);
    assert_eq!(Rgb565::from_rgb888(255, 255, 255), Rgb565::WHITE);
}

#[test]
fn rgb888_expansion_uses_all_output_bits() {
    assert_eq!(Rgb565::BLACK.to_rgb888(), (0, 0, 0));
    assert_eq!(Rgb565::WHITE.to_rgb888(), (255, 255, 255));
    assert_eq!(Rgb565::RED.to_rgb888(), (255, 0, 0));
    assert_eq!(Rgb565::GREEN.to_rgb888(), (0, 255, 0));
    assert_eq!(Rgb565::BLUE.to_rgb888(), (0, 0, 255));
}

#[test]
fn big_endian_bytes_match_display_wire_order() {
    let color = Rgb565::new(0xf81f);
    assert_eq!(color.to_be_bytes(), [0xf8, 0x1f]);
    assert_eq!(Rgb565::from_be_bytes([0xf8, 0x1f]), color);
}
