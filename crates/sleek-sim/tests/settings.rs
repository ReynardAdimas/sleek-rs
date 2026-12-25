use sleek_core::{BandRenderer, Event, Rgb565, Theme};
use sleek_demo::{
    profile::{BAND_PIXELS, PANEL_SIZE},
    settings::SettingsApp,
};
use sleek_sim::VirtualPanel;

const DEFAULTS: [u16; 8] = [70, 50, 50, 50, 80, 50, 50, 50];

fn render_settings(app: &SettingsApp) -> VirtualPanel {
    let panel = VirtualPanel::new(PANEL_SIZE);
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = BandRenderer::new(panel, &mut band).unwrap();
    renderer.render(|canvas| app.draw(canvas)).unwrap();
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

fn assert_defaults(app: &SettingsApp) {
    for (index, expected) in DEFAULTS.into_iter().enumerate() {
        assert_eq!(
            app.slider(index).unwrap().value(),
            expected,
            "slider {index}"
        );
    }
}

#[test]
fn focus_and_scrolling_cover_the_whole_list() {
    let mut app = SettingsApp::new();
    assert_eq!(app.list_state().focus().index(), Some(0));
    assert_eq!(app.list_state().scroll_y(), 0);

    app.handle_event(Event::Rotate(2));
    assert_eq!(app.list_state().focus().index(), Some(2));
    assert_eq!(app.list_state().scroll_y(), 0);

    app.handle_event(Event::Rotate(3));
    assert_eq!(app.list_state().focus().index(), Some(5));
    assert_eq!(app.list_state().scroll_y(), 12);

    app.handle_event(Event::Rotate(3));
    assert_eq!(app.list_state().focus().index(), Some(8));
    assert_eq!(app.list_state().scroll_y(), 108);

    app.handle_event(Event::Rotate(1));
    assert_eq!(app.list_state().focus().index(), Some(8));
    assert_eq!(app.list_state().scroll_y(), 108);

    app.handle_event(Event::Rotate(-8));
    assert_eq!(app.list_state().focus().index(), Some(0));
    assert_eq!(app.list_state().scroll_y(), 0);
}

#[test]
fn editing_changes_values_without_moving_focus() {
    let mut app = SettingsApp::new();
    app.handle_event(Event::SelectPress);
    assert!(app.slider(0).unwrap().is_pressed());
    app.handle_event(Event::SelectRelease);
    assert!(app.slider(0).unwrap().is_editing());

    app.handle_event(Event::Rotate(1));
    assert_eq!(app.slider(0).unwrap().value(), 75);
    assert_eq!(app.list_state().focus().index(), Some(0));
    assert_eq!(app.list_state().scroll_y(), 0);

    app.handle_event(Event::Rotate(-20));
    assert_eq!(app.slider(0).unwrap().value(), 0);
    app.handle_event(Event::Rotate(30));
    assert_eq!(app.slider(0).unwrap().value(), 100);

    app.handle_event(Event::Back);
    assert!(!app.slider(0).unwrap().is_editing());
    assert_eq!(app.slider(0).unwrap().value(), 100);
}

#[test]
fn losing_focus_before_release_does_not_enter_edit_mode() {
    let mut app = SettingsApp::new();
    app.handle_event(Event::SelectPress);
    app.handle_event(Event::Rotate(1));
    app.handle_event(Event::SelectRelease);

    assert_eq!(app.list_state().focus().index(), Some(1));
    assert!(!app.slider(0).unwrap().is_editing());
    assert!(!app.slider(1).unwrap().is_editing());
    assert!(!app.slider(0).unwrap().is_pressed());
}

#[test]
fn reset_restores_defaults_without_jumping_focus_or_scroll() {
    let mut app = SettingsApp::new();
    app.handle_event(Event::Rotate(4));
    app.handle_event(Event::SelectPress);
    app.handle_event(Event::SelectRelease);
    app.handle_event(Event::Rotate(6));
    assert_eq!(app.slider(4).unwrap().value(), 100);
    app.handle_event(Event::Back);
    app.handle_event(Event::Rotate(4));
    assert_eq!(app.list_state().focus().index(), Some(8));
    assert_eq!(app.list_state().scroll_y(), 108);

    app.handle_event(Event::SelectPress);
    app.handle_event(Event::SelectRelease);
    assert_defaults(&app);
    assert_eq!(app.list_state().focus().index(), Some(8));
    assert_eq!(app.list_state().scroll_y(), 108);

    app.handle_event(Event::Back);
    assert_eq!(app.list_state().focus().index(), Some(8));
}

#[test]
fn snapshots_cover_initial_scrolled_editing_and_reset_states() {
    let theme = Theme::DARK;
    let initial = SettingsApp::new();
    let initial_panel = render_settings(&initial);
    assert_eq!(initial_panel.pixel(8, 56), Some(theme.accent));
    assert_eq!(render_settings(&initial).pixels(), initial_panel.pixels());

    let mut editing = SettingsApp::new();
    editing.handle_event(Event::SelectPress);
    editing.handle_event(Event::SelectRelease);
    editing.handle_event(Event::Rotate(2));
    let editing_panel = render_settings(&editing);
    assert_eq!(editing_panel.pixel(9, 57), Some(theme.accent));

    let mut scrolled = SettingsApp::new();
    scrolled.handle_event(Event::Rotate(4));
    scrolled.handle_event(Event::SelectPress);
    scrolled.handle_event(Event::SelectRelease);
    scrolled.handle_event(Event::Rotate(6));
    scrolled.handle_event(Event::Back);
    scrolled.handle_event(Event::Rotate(4));
    let scrolled_panel = render_settings(&scrolled);
    assert_eq!(scrolled_panel.pixel(8, 204), Some(theme.accent));

    let mut reset = scrolled;
    reset.handle_event(Event::SelectPress);
    reset.handle_event(Event::SelectRelease);
    let reset_panel = render_settings(&reset);
    assert_defaults(&reset);

    assert_eq!(
        fingerprint(&initial_panel),
        0x56ec_2fec_662e_10bf,
        "initial snapshot changed"
    );
    assert_eq!(
        fingerprint(&editing_panel),
        0xbb88_0d77_a52d_a4f1,
        "editing snapshot changed"
    );
    assert_eq!(
        fingerprint(&scrolled_panel),
        0xae52_f978_8665_aa2b,
        "scrolled snapshot changed"
    );
    assert_eq!(
        fingerprint(&reset_panel),
        0xaae7_62f1_00c9_02e5,
        "reset snapshot changed"
    );
}
