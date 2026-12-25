use sleek_core::{BandRenderer, Event, Rect, Rgb565, Theme};
use sleek_demo::{
    button_demo::{ButtonDemo, DemoAction},
    profile::{BAND_PIXELS, PANEL_SIZE},
};
use sleek_sim::VirtualPanel;

fn render_demo(demo: &ButtonDemo) -> VirtualPanel {
    let panel = VirtualPanel::new(PANEL_SIZE);
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = BandRenderer::new(panel, &mut band).unwrap();
    renderer.render(|canvas| demo.draw(canvas)).unwrap();
    renderer.into_display()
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

#[test]
fn focus_and_activation_follow_input_contract() {
    let mut demo = ButtonDemo::new();
    assert_eq!(demo.focus().index(), Some(0));
    assert_eq!(demo.last_action(), DemoAction::Ready);

    demo.handle_event(Event::Rotate(-1));
    assert_eq!(demo.focus().index(), Some(0));
    demo.handle_event(Event::Rotate(1));
    assert_eq!(demo.focus().index(), Some(1));
    demo.handle_event(Event::Rotate(1));
    assert_eq!(demo.focus().index(), Some(1));
    demo.handle_event(Event::Rotate(-1));
    assert_eq!(demo.focus().index(), Some(0));

    demo.handle_event(Event::SelectPress);
    assert!(demo.button_state(0).unwrap().is_pressed());
    demo.handle_event(Event::SelectRelease);
    assert_eq!(demo.last_action(), DemoAction::Applied);
    assert!(!demo.button_state(0).unwrap().is_pressed());

    demo.handle_event(Event::Rotate(1));
    demo.handle_event(Event::SelectPress);
    demo.handle_event(Event::SelectRelease);
    assert_eq!(demo.last_action(), DemoAction::Reset);

    demo.handle_event(Event::Back);
    assert_eq!(demo.last_action(), DemoAction::Back);
}

#[test]
fn losing_focus_before_release_does_not_activate() {
    let mut demo = ButtonDemo::new();
    demo.handle_event(Event::SelectPress);
    demo.handle_event(Event::Rotate(1));
    demo.handle_event(Event::SelectRelease);

    assert_eq!(demo.focus().index(), Some(1));
    assert_eq!(demo.last_action(), DemoAction::Ready);
    assert!(!demo.button_state(0).unwrap().is_pressed());
}

#[test]
fn snapshots_cover_normal_focused_pressed_disabled_and_activation() {
    let theme = Theme::DARK;
    let initial = ButtonDemo::new();
    let initial_panel = render_demo(&initial);
    assert_eq!(render_demo(&initial).pixels(), initial_panel.pixels());
    assert_eq!(initial_panel.pixel(12, 44), Some(theme.accent));
    assert_eq!(initial_panel.pixel(12, 84), Some(theme.border.color));
    assert_eq!(initial_panel.pixel(12, 124), Some(theme.muted_text));

    let mut pressed = ButtonDemo::new();
    pressed.handle_event(Event::SelectPress);
    let pressed_panel = render_demo(&pressed);
    assert_eq!(pressed_panel.pixel(14, 46), Some(theme.accent));

    let mut reset_focused = ButtonDemo::new();
    reset_focused.handle_event(Event::Rotate(1));
    let reset_panel = render_demo(&reset_focused);
    assert_eq!(reset_panel.pixel(12, 44), Some(theme.border.color));
    assert_eq!(reset_panel.pixel(12, 84), Some(theme.accent));

    let mut applied = ButtonDemo::new();
    applied.handle_event(Event::SelectPress);
    applied.handle_event(Event::SelectRelease);
    let applied_panel = render_demo(&applied);
    assert!(
        colored_pixels(
            &applied_panel,
            Rect::from_xywh(84, 164, 144, 16),
            theme.accent,
        ) > 0
    );

    assert_eq!(
        fingerprint(&initial_panel),
        0xd994_c9d8_970e_be77,
        "initial snapshot changed"
    );
    assert_eq!(
        fingerprint(&pressed_panel),
        0x5e89_1d2c_2aeb_bc2f,
        "pressed snapshot changed"
    );
    assert_eq!(
        fingerprint(&reset_panel),
        0xff8c_7943_b63d_c83f,
        "reset-focus snapshot changed"
    );
    assert_eq!(
        fingerprint(&applied_panel),
        0xa569_3df7_ed7d_3157,
        "applied snapshot changed"
    );
}
