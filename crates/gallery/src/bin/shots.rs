//! Renders every gallery example to a PNG without a display.
//!
//! Usage: `shots [DIRECTORY]`. An example with a hover position gets a second
//! file, `<name>-hover.png`, taken with the pointer there. The tool then moves
//! the pointer and prints how long the page takes to draw again.

use std::{
    borrow::Cow,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use gallery::{FONT, FONT_FAMILY, examples};
use gpui::{
    AnyView, AnyWindowHandle, AppContext, Context, HeadlessAppContext, InputEvent, IntoElement,
    MouseMoveEvent, ParentElement, PlatformTextSystem, Render, Styled, Window, div, point, px, rgb,
    size,
};

const PAGE_WIDTH: f32 = 800.0;
const PAGE_HEIGHT: f32 = 480.0;
/// How many frames are timed under a moving pointer.
const REDRAWS: usize = 21;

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

fn save(cx: &mut HeadlessAppContext, window: AnyWindowHandle, path: PathBuf) -> gpui::Result<()> {
    cx.run_until_parked();
    let image = cx.capture_screenshot(window)?;
    image.save(&path)?;
    println!("{} {}x{}", path.display(), image.width(), image.height());
    Ok(())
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

fn main() -> gpui::Result<()> {
    log::set_logger(&StderrLog).ok();
    log::set_max_level(log::LevelFilter::Info);

    let directory = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "shots".into()));
    std::fs::create_dir_all(&directory)?;

    let mut cx = HeadlessAppContext::with_platform(text_system(), Arc::new(()), || {
        gpui_platform::current_headless_renderer()
    });
    cx.update(|cx| cx.text_system().add_fonts(vec![Cow::Borrowed(FONT)]))?;

    for example in examples() {
        let window = cx.open_window(size(px(PAGE_WIDTH), px(PAGE_HEIGHT)), |_, cx| {
            let example = (example.open)(cx);
            cx.new(|_| Page { example })
        })?;
        save(
            &mut cx,
            window.into(),
            directory.join(format!("{}.png", example.name)),
        )?;

        if let Some((x, y)) = example.hover {
            cx.update_window(window.into(), |_, window, cx| {
                let pointer = MouseMoveEvent {
                    position: point(px(x), px(y)),
                    ..Default::default()
                };
                window.dispatch_event(pointer.to_platform_input(), cx);
            })?;
            save(
                &mut cx,
                window.into(),
                directory.join(format!("{}-hover.png", example.name)),
            )?;
            let redraw = redraw_time(&mut cx, window.into(), (x, y))?;
            println!(
                "{} redraws under the pointer in {:.2} ms",
                example.name,
                redraw.as_secs_f64() * 1e3
            );
        }
    }
    Ok(())
}
