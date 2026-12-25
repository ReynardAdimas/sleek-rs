//! Host runner for the Display settings application with partial redraws.

use std::{error::Error, fs, path::PathBuf, process};

#[cfg(feature = "window")]
use std::time::Duration;

use sleek_core::{BandRenderer, RenderError, Rgb565};

#[cfg(feature = "window")]
use sleek_core::{Damage, Point, Rect};
use sleek_demo::{
    profile::{BAND_PIXELS, PANEL_SIZE},
    settings::SettingsApp,
};
use sleek_sim::{PanelError, VirtualPanel};

const DEFAULT_OUTPUT: &str = "target/settings-demo.ppm";
const USAGE: &str = "Usage: sleek-menu-demo [--headless [OUTPUT.ppm]] [--scale 1|2|4|8|16|32]\n\nControls: arrows move focus or edit values, Enter/Space selects, Esc leaves\nedit mode. Close the window to exit. Use --no-default-features for a windowless build.";

struct Options {
    headless: bool,
    output: PathBuf,
    scale: u32,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("sleek-menu-demo: {error}\n\n{USAGE}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let options = parse_args()?;

    if options.headless {
        let panel = render_demo(&SettingsApp::new())?;
        if let Some(parent) = options
            .output
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        panel.save_ppm(&options.output)?;
        println!("wrote {}", options.output.display());
        return Ok(());
    }

    run_window(options.scale)
}

fn render_demo(demo: &SettingsApp) -> Result<VirtualPanel, RenderError<PanelError>> {
    let panel = VirtualPanel::new(PANEL_SIZE);
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = BandRenderer::new(panel, &mut band)?;
    renderer.render(|canvas| demo.draw(canvas))?;
    Ok(renderer.into_display())
}

fn parse_args() -> Result<Options, Box<dyn Error>> {
    let mut options = Options {
        headless: !cfg!(feature = "window"),
        output: PathBuf::from(DEFAULT_OUTPUT),
        scale: 2,
    };
    let mut args = std::env::args().skip(1).peekable();

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            "--headless" => {
                options.headless = true;
                if args.peek().is_some_and(|path| !path.starts_with('-')) {
                    options.output = PathBuf::from(args.next().expect("peeked argument exists"));
                }
            }
            "--scale" => {
                let value = args.next().ok_or("--scale requires a value")?;
                options.scale = value.parse()?;
            }
            _ => return Err(format!("unknown argument: {argument}").into()),
        }
    }

    Ok(options)
}

#[cfg(feature = "window")]
fn run_window(scale: u32) -> Result<(), Box<dyn Error>> {
    use sleek_sim::{Scale, SimulatorWindow};

    let scale = match scale {
        1 => Scale::X1,
        2 => Scale::X2,
        4 => Scale::X4,
        8 => Scale::X8,
        16 => Scale::X16,
        32 => Scale::X32,
        _ => return Err("scale must be one of 1, 2, 4, 8, 16, or 32".into()),
    };
    let mut demo = SettingsApp::new();
    let mut window = SimulatorWindow::new("sleek-rs — Display settings", PANEL_SIZE, scale)?;
    let mut band = [Rgb565::BLACK; BAND_PIXELS];
    let mut renderer = BandRenderer::new(VirtualPanel::new(PANEL_SIZE), &mut band)?;
    renderer.render(|canvas| demo.draw(canvas))?;

    while window.is_open() {
        let events = window.poll_events();
        if !events.is_empty() {
            let mut damage = Damage::new(Rect::new(Point::ZERO, PANEL_SIZE));
            for event in events {
                damage.extend(&demo.handle_event(event));
            }
            renderer.render_dirty(&damage, |canvas| demo.draw(canvas))?;
        }
        window.present(renderer.display())?;
        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}

#[cfg(not(feature = "window"))]
fn run_window(_scale: u32) -> Result<(), Box<dyn Error>> {
    Err("window support is disabled; rebuild with --features window".into())
}
