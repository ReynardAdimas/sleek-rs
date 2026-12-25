use sleek_core::{BandRenderer, Damage, Event, Rect, Rgb565};
use sleek_demo::{
    profile::{BAND_PIXELS, PANEL_SIZE},
    settings::SettingsApp,
};
use sleek_sim::{Flush, RecordingPanel, VirtualPanel};

fn screen() -> Rect {
    Rect::from_xywh(0, 0, 240, 240)
}

fn viewport() -> Rect {
    Rect::from_xywh(8, 56, 224, 176)
}

fn row(index: i32) -> Rect {
    Rect::from_xywh(8, 56 + index * 32, 224, 28)
}

fn render_reference(app: &SettingsApp) -> VirtualPanel {
    let panel = VirtualPanel::new(PANEL_SIZE);
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = BandRenderer::new(panel, &mut band).unwrap();
    renderer.render(|canvas| app.draw(canvas)).unwrap();
    renderer.into_display()
}

fn renderer<'a>(app: &SettingsApp, band: &'a mut [Rgb565]) -> BandRenderer<'a, RecordingPanel> {
    let panel = RecordingPanel::new(PANEL_SIZE);
    let mut renderer = BandRenderer::new(panel, band).unwrap();
    renderer.render(|canvas| app.draw(canvas)).unwrap();
    renderer.display_mut().clear_log();
    renderer
}

#[test]
fn settings_events_return_the_documented_damage() {
    let mut app = SettingsApp::new();
    let damage = app.handle_event(Event::Rotate(1));
    assert_eq!(damage.rects(), &[row(0), row(1)]);

    let mut app = SettingsApp::new();
    assert!(app.handle_event(Event::Rotate(-1)).is_empty());

    let mut app = SettingsApp::new();
    assert_eq!(app.handle_event(Event::Rotate(6)).rects(), &[viewport()]);

    let mut app = SettingsApp::new();
    assert_eq!(app.handle_event(Event::SelectPress).rects(), &[row(0)]);
    assert_eq!(app.handle_event(Event::SelectRelease).rects(), &[row(0)]);
    assert_eq!(app.handle_event(Event::Rotate(1)).rects(), &[row(0)]);
    assert_eq!(app.handle_event(Event::Back).rects(), &[row(0)]);

    let mut app = SettingsApp::new();
    app.handle_event(Event::Rotate(8));
    app.handle_event(Event::SelectPress);
    assert_eq!(
        app.handle_event(Event::SelectRelease).rects(),
        &[viewport()]
    );

    let full = Damage::full(screen());
    assert_eq!(full.rects(), &[screen()]);
}

#[test]
fn focus_change_flushes_only_old_and_new_rows() {
    let mut app = SettingsApp::new();
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = renderer(&app, &mut band);
    let damage = app.handle_event(Event::Rotate(1));

    renderer
        .render_dirty(&damage, |canvas| app.draw(canvas))
        .unwrap();

    assert_eq!(
        renderer.display().flushes(),
        &[
            Flush {
                area: Rect::from_xywh(8, 56, 224, 8),
                stride: 240
            },
            Flush {
                area: Rect::from_xywh(8, 64, 224, 16),
                stride: 240
            },
            Flush {
                area: Rect::from_xywh(8, 80, 224, 4),
                stride: 240
            },
            Flush {
                area: Rect::from_xywh(8, 88, 224, 8),
                stride: 240
            },
            Flush {
                area: Rect::from_xywh(8, 96, 224, 16),
                stride: 240
            },
            Flush {
                area: Rect::from_xywh(8, 112, 224, 4),
                stride: 240
            },
        ]
    );

    let reference = render_reference(&app);
    assert_eq!(renderer.display().panel().pixels(), reference.pixels());
}

#[test]
fn slider_edit_flushes_only_the_active_row_and_matches_full_render() {
    let mut app = SettingsApp::new();
    app.handle_event(Event::SelectPress);
    app.handle_event(Event::SelectRelease);

    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = renderer(&app, &mut band);
    let damage = app.handle_event(Event::Rotate(1));
    renderer
        .render_dirty(&damage, |canvas| app.draw(canvas))
        .unwrap();

    assert_eq!(
        renderer.display().flushes(),
        &[
            Flush {
                area: Rect::from_xywh(8, 56, 224, 8),
                stride: 240
            },
            Flush {
                area: Rect::from_xywh(8, 64, 224, 16),
                stride: 240
            },
            Flush {
                area: Rect::from_xywh(8, 80, 224, 4),
                stride: 240
            },
        ]
    );

    let reference = render_reference(&app);
    assert_eq!(renderer.display().panel().pixels(), reference.pixels());
}
