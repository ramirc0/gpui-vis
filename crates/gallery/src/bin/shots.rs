//! Renders every gallery example to a PNG without a display.
//!
//! Usage: `shots [--compare GOLDENS] [DIRECTORY]`. An example with a hover
//! position gets a second file, `<name>-hover.png`, taken with the pointer
//! there. The tool then moves the pointer and prints how long the page takes
//! to draw again.
//!
//! With `--compare`, each screenshot is checked against the file of the same
//! name in `GOLDENS`. The tool lists the ones that differ and fails.

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
    time::{Duration, Instant},
};

use gallery::{FONT, FONT_FAMILY, examples};
use gpui::{
    AnyView, AnyWindowHandle, AppContext, Context, HeadlessAppContext, InputEvent, IntoElement,
    MouseMoveEvent, ParentElement, PlatformTextSystem, Render, Styled, Window, div, point, px, rgb,
    size,
};
use image::RgbaImage;

const PAGE_WIDTH: f32 = 800.0;
const PAGE_HEIGHT: f32 = 480.0;
/// How many frames are timed under a moving pointer.
const REDRAWS: usize = 21;
/// How far a color channel may be from its golden, out of 255. Moving a shape
/// by a rounding error shifts its edge pixels by 2. A real change shifts some by 50 or more.
const TOLERANCE: u8 = 16;

/// Prints GPUI's warnings, and which GPU adapter it picked.
struct StderrLog;

impl log::Log for StderrLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!("[{}] {}", record.level(), record.args());
        }
    }

    fn flush(&self) {}
}

#[cfg(target_os = "linux")]
fn text_system() -> Arc<dyn PlatformTextSystem> {
    Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        FONT_FAMILY,
    ))
}

#[cfg(not(target_os = "linux"))]
fn text_system() -> Arc<dyn PlatformTextSystem> {
    gpui_platform::current_platform(true).text_system()
}

/// The page around an example. The headless target starts black, so the page paints its own background.
struct Page {
    example: AnyView,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(gpui::white())
            .text_color(rgb(0x1f2937))
            .font_family(FONT_FAMILY)
            .child(self.example.clone())
    }
}

/// The screenshots to write, and the goldens to check them against.
struct Shots {
    directory: PathBuf,
    goldens: Option<PathBuf>,
    /// One line for each screenshot that does not match its golden.
    mismatches: Vec<String>,
}

impl Shots {
    /// Writes the window's content to `<stem>.png` and checks it against its golden.
    fn save(
        &mut self,
        cx: &mut HeadlessAppContext,
        window: AnyWindowHandle,
        stem: &str,
    ) -> gpui::Result<()> {
        cx.run_until_parked();
        let image = cx.capture_screenshot(window)?;
        let file = format!("{stem}.png");
        let path = self.directory.join(&file);
        image.save(&path)?;
        println!("{} {}x{}", path.display(), image.width(), image.height());
        if let Some(goldens) = &self.goldens
            && let Some(difference) = difference(&image, &goldens.join(&file))
        {
            self.mismatches.push(format!("{file} {difference}"));
        }
        Ok(())
    }
}

/// Says how `image` differs from the golden at `path`. Returns `None` if they match within [`TOLERANCE`].
fn difference(image: &RgbaImage, path: &Path) -> Option<String> {
    let Ok(golden) = image::open(path) else {
        return Some("has no readable golden".into());
    };
    let golden = golden.to_rgba8();
    if golden.dimensions() != image.dimensions() {
        let (width, height) = golden.dimensions();
        return Some(format!("has a golden of another size, {width}x{height}"));
    }
    let far = |(ours, theirs): &(&image::Rgba<u8>, &image::Rgba<u8>)| {
        let channels = ours.0.iter().zip(theirs.0);
        channels.into_iter().any(|(a, b)| a.abs_diff(b) > TOLERANCE)
    };
    let pixels = image.pixels().zip(golden.pixels()).filter(far).count();
    (pixels > 0).then(|| format!("differs from its golden in {pixels} pixels"))
}

/// Returns the median time to build a frame after the pointer moves beside `(x, y)`.
///
/// The time covers layout, the chart's closure and painting into the scene. It leaves out the GPU.
fn redraw_time(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    (x, y): (f32, f32),
) -> gpui::Result<Duration> {
    let mut times = Vec::with_capacity(REDRAWS);
    for step in 0..REDRAWS {
        times.push(cx.update_window(window, |_, window, cx| {
            let pointer = MouseMoveEvent {
                position: point(px(x + (step % 2) as f32), px(y)),
                ..Default::default()
            };
            window.dispatch_event(pointer.to_platform_input(), cx);
            let start = Instant::now();
            window.draw(cx).clear(cx);
            start.elapsed()
        })?);
    }
    times.sort();
    Ok(times[REDRAWS / 2])
}

fn main() -> gpui::Result<ExitCode> {
    log::set_logger(&StderrLog).ok();
    log::set_max_level(log::LevelFilter::Info);

    let mut shots = Shots {
        directory: "shots".into(),
        goldens: None,
        mismatches: Vec::new(),
    };
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--compare" {
            shots.goldens = arguments.next().map(PathBuf::from);
        } else {
            shots.directory = argument.into();
        }
    }
    std::fs::create_dir_all(&shots.directory)?;

    let mut cx = HeadlessAppContext::with_platform(text_system(), Arc::new(()), || {
        gpui_platform::current_headless_renderer()
    });
    cx.update(|cx| cx.text_system().add_fonts(vec![Cow::Borrowed(FONT)]))?;

    for example in examples() {
        let window = cx.open_window(size(px(PAGE_WIDTH), px(PAGE_HEIGHT)), |_, cx| {
            let example = (example.open)(cx);
            cx.new(|_| Page { example })
        })?;
        shots.save(&mut cx, window.into(), example.name)?;

        if let Some((x, y)) = example.hover {
            cx.update_window(window.into(), |_, window, cx| {
                let pointer = MouseMoveEvent {
                    position: point(px(x), px(y)),
                    ..Default::default()
                };
                window.dispatch_event(pointer.to_platform_input(), cx);
            })?;
            shots.save(&mut cx, window.into(), &format!("{}-hover", example.name))?;
            let redraw = redraw_time(&mut cx, window.into(), (x, y))?;
            println!(
                "{} redraws under the pointer in {:.2} ms",
                example.name,
                redraw.as_secs_f64() * 1e3
            );
        }
    }
    for mismatch in &shots.mismatches {
        eprintln!("{mismatch}");
    }
    Ok(if shots.mismatches.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
