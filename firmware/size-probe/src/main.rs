#![no_std]
#![no_main]

use core::convert::Infallible;

use cortex_m_rt::entry;
use panic_halt as _;
use sleek_core::{BandRenderer, Display, Event, Rect, Rgb565, Size};
use sleek_demo::{
    profile::{BAND_PIXELS, PANEL_SIZE},
    settings::SettingsApp,
};

/// A display backend that consumes pixels without requiring hardware.
struct NullDisplay;

impl Display for NullDisplay {
    type Error = Infallible;

    fn size(&self) -> Size {
        PANEL_SIZE
    }

    fn flush(&mut self, area: Rect, pixels: &[Rgb565], stride: usize) -> Result<(), Self::Error> {
        core::hint::black_box((area, pixels, stride));
        Ok(())
    }
}

#[entry]
fn main() -> ! {
    let mut app = SettingsApp::new();
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = match BandRenderer::new(NullDisplay, &mut band) {
        Ok(renderer) => renderer,
        Err(_) => halt(),
    };

    if renderer.render(|canvas| app.draw(canvas)).is_err() {
        halt();
    }

    let damage = app.handle_event(Event::Rotate(1));
    if renderer
        .render_dirty(&damage, |canvas| app.draw(canvas))
        .is_err()
    {
        halt();
    }

    core::hint::black_box(app.list_state());
    loop {
        cortex_m::asm::wfi();
    }
}

fn halt() -> ! {
    loop {
        cortex_m::asm::wfi();
    }
}
