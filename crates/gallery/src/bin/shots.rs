//! Renders every gallery example to a PNG without a display.
//!
//! Usage: `shots [--compare GOLDENS] [DIRECTORY]`. An example that names a
//! pointer action gets a second file, such as `<name>-hover.png`, taken after
//! that action. The tool then repeats the last step of the action and prints
//! how long the page takes to draw again.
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

use gallery::{FONT, FONT_FAMILY, Pointer, examples};
use gpui::{
    AnyView, AnyWindowHandle, AppContext, Context, HeadlessAppContext, InputEvent, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, PlatformInput, PlatformTextSystem,
    Render, ScrollDelta, ScrollEvent, Styled, Window, div, point, px, rgb, size,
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

/// Returns the events that carry out `pointer`, and the stem suffix of the screenshot taken after them.
///
/// `step` nudges the last event. Alternating it gives a page something new to draw each time.
fn action(pointer: Pointer, step: usize) -> (&'static str, Vec<PlatformInput>) {
    let nudge = (step % 2) as f32;
    let at = |(x, y): (f32, f32)| point(px(x), px(y));
    let left = Some(MouseButton::Left);
    match pointer {
        Pointer::Away => ("", Vec::new()),
        Pointer::Hover(x, y) => {
            let rest = MouseMoveEvent {
                position: at((x + nudge, y)),
                ..Default::default()
            };
            ("-hover", vec![rest.to_platform_input()])
        }
        Pointer::Drag(from, to) => {
            let press = MouseDownEvent {
                position: at(from),
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            };
            let pull = MouseMoveEvent {
                position: at((to.0 + nudge, to.1)),
                pressed_button: left,
                ..Default::default()
            };
            (
                "-drag",
                vec![press.to_platform_input(), pull.to_platform_input()],
            )
        }
        Pointer::Trace(path) => {
            let mut events = Vec::new();
            for (place, position) in path.iter().enumerate() {
                let last = place + 1 == path.len();
                let nudged = (position.0 + if last { nudge } else { 0.0 }, position.1);
                events.push(match place {
                    0 => MouseDownEvent {
                        position: at(*position),
                        button: MouseButton::Left,
                        click_count: 1,
                        ..Default::default()
                    }
                    .to_platform_input(),
                    _ => MouseMoveEvent {
                        position: at(nudged),
                        pressed_button: left,
                        ..Default::default()
                    }
                    .to_platform_input(),
                });
            }
            ("-drag", events)
        }
        Pointer::Scroll(position, pixels) => {
            let turn = ScrollEvent {
                position: at(position),
                delta: ScrollDelta::Pixels(point(px(0.), px(pixels * (1.0 - 2.0 * nudge)))),
                ..Default::default()
            };
            ("-scroll", vec![turn.to_platform_input()])
        }
    }
}

/// Returns the median time to build a frame after the last step of `pointer` is repeated.
///
/// The time covers layout, the chart's closure and painting into the scene. It leaves out the GPU.
fn redraw_time(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    pointer: Pointer,
) -> gpui::Result<Duration> {
    let mut times = Vec::with_capacity(REDRAWS);
    for step in 1..=REDRAWS {
        cx.update_window(window, |_, window, cx| {
            if let Some(last) = action(pointer, step).1.pop() {
                window.dispatch_event(last, cx);
            }
        })?;
        cx.run_until_parked();
        times.push(cx.update_window(window, |_, window, cx| {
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

        let (suffix, events) = action(example.pointer, 0);
        if !events.is_empty() {
            cx.update_window(window.into(), |_, window, cx| {
                for event in events {
                    window.dispatch_event(event, cx);
                }
            })?;
            shots.save(&mut cx, window.into(), &format!("{}{suffix}", example.name))?;
            let redraw = redraw_time(&mut cx, window.into(), example.pointer)?;
            println!(
                "{} redraws after {} in {:.2} ms",
                example.name,
                &suffix[1..],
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
