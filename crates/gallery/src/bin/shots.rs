//! Renders every gallery example to a PNG without a display.

use std::{borrow::Cow, path::PathBuf, sync::Arc};

use gpui::{
    AppContext as _, Context, HeadlessAppContext, PlatformTextSystem, Render, Window, div,
    prelude::*, px, rgb, size,
};

const FAMILY: &str = "Hanken Grotesk";
const FONT: &[u8] = include_bytes!("../../assets/fonts/HankenGrotesk-Regular.otf");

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
        FAMILY,
    ))
}

#[cfg(not(target_os = "linux"))]
fn text_system() -> Arc<dyn PlatformTextSystem> {
    gpui_platform::current_platform(true).text_system()
}

struct Probe;

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x1a1a1a))
            .font_family(FAMILY)
            .p_4()
            .child("gpui-vis headless probe: Hanken Grotesk 0123456789")
            .child(div().mt_2().size_16().bg(rgb(0x3366cc)).rounded_md())
    }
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

    let window = cx.open_window(size(px(480.), px(160.)), |_, cx| cx.new(|_| Probe))?;
    cx.run_until_parked();
    let image = cx.capture_screenshot(window.into())?;
    let path = directory.join("probe.png");
    image.save(&path)?;
    println!("{} {}x{}", path.display(), image.width(), image.height());
    Ok(())
}
