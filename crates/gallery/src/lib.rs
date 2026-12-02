//! Example charts for gpui-vis.
//!
//! The windowed gallery and the screenshot tool both list their pages from [`examples`].
//! The windowed gallery also shows what each redraw costs, with [`pace`].

pub mod data;
pub mod examples;
pub mod pace;
pub mod zooming;

use gpui::{AnyView, App};

/// The font family the gallery sets on its root element.
pub const FONT_FAMILY: &str = "Hanken Grotesk";

/// Hanken Grotesk Regular, bundled so screenshots do not depend on installed fonts.
pub const FONT: &[u8] = include_bytes!("../assets/fonts/HankenGrotesk-Regular.otf");

/// One gallery page.
pub struct Example {
    /// The page's name, also the stem of its screenshot file.
    pub name: &'static str,
    /// Creates the page's view.
    pub open: fn(&mut App) -> AnyView,
    /// What the pointer does for the page's second screenshot.
    pub pointer: Pointer,
}

/// What the pointer does on a page before its second screenshot. Positions are relative to the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    /// Nothing. The page has one screenshot.
    Away,
    /// Rests at a position. The screenshot is `<name>-hover.png`.
    Hover(f32, f32),
    /// Presses the left button at the first position and moves to the second. The screenshot is `<name>-drag.png`.
    Drag((f32, f32), (f32, f32)),
    /// Presses the left button at the first position and moves through the others. The screenshot is `<name>-drag.png`.
    Trace(&'static [(f32, f32)]),
    /// Scrolls up at a position by a number of pixels. The screenshot is `<name>-scroll.png`.
    Scroll((f32, f32), f32),
}

/// Returns every gallery page, in display order.
pub fn examples() -> Vec<Example> {
    vec![
        Example {
            name: "line",
            open: examples::line::open,
            pointer: Pointer::Hover(420.0, 200.0),
        },
        Example {
            name: "area",
            open: examples::area::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "curves",
            open: examples::curves::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "radial",
            open: examples::radial::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "radar",
            open: examples::radar::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "bars",
            open: examples::bars::open,
            pointer: Pointer::Hover(300.0, 300.0),
        },
        Example {
            name: "grouped",
            open: examples::grouped::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "stacked",
            open: examples::stacked::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "stacked-areas",
            open: examples::stacked_areas::open,
            pointer: Pointer::Hover(700.0, 250.0),
        },
        Example {
            name: "streamgraph",
            open: examples::streamgraph::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "dots",
            open: examples::dots::open,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "donut",
            open: examples::donut::open,
            pointer: Pointer::Hover(560.0, 150.0),
        },
        Example {
            name: "radial-bars",
            open: examples::radial_bars::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "glyphs",
            open: examples::glyphs::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "links",
            open: examples::links::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "brush",
            open: examples::brush::open,
            pointer: Pointer::Drag((200.0, 200.0), (330.0, 240.0)),
        },
        Example {
            name: "zoom",
            open: examples::zoom::open,
            pointer: Pointer::Scroll((300.0, 180.0), 400.0),
        },
        Example {
            name: "drag",
            open: examples::drag::open,
            pointer: Pointer::Drag((273.0, 109.0), (520.0, 330.0)),
        },
        Example {
            name: "voronoi",
            open: examples::voronoi::open,
            pointer: Pointer::Hover(430.0, 250.0),
        },
        Example {
            name: "annotation",
            open: examples::annotation::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "threshold",
            open: examples::threshold::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "xy-chart",
            open: examples::xy_chart::open,
            pointer: Pointer::Hover(420.0, 200.0),
        },
        Example {
            name: "xy-grouped",
            open: examples::xy_chart::open_grouped,
            pointer: Pointer::Hover(300.0, 300.0),
        },
        Example {
            name: "xy-stacked",
            open: examples::xy_chart::open_stacked,
            pointer: Pointer::Hover(520.0, 250.0),
        },
        Example {
            name: "xy-lines",
            open: examples::xy_chart::open_lines,
            pointer: Pointer::Hover(500.0, 250.0),
        },
        Example {
            name: "xy-dots",
            open: examples::xy_chart::open_dots,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "tree",
            open: examples::tree::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "dendrogram",
            open: examples::dendrogram::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "treemap",
            open: examples::treemap::open,
            pointer: Pointer::Hover(300.0, 200.0),
        },
        Example {
            name: "pack",
            open: examples::pack::open,
            pointer: Pointer::Hover(330.0, 250.0),
        },
        Example {
            name: "partition",
            open: examples::partition::open,
            pointer: Pointer::Hover(480.0, 130.0),
        },
        Example {
            name: "sankey",
            open: examples::sankey::open,
            pointer: Pointer::Hover(346.0, 100.0),
        },
        Example {
            name: "chord",
            open: examples::chord::open,
            pointer: Pointer::Hover(598.0, 240.0),
        },
        Example {
            name: "heatscatter",
            open: examples::benchmark_dots::open_heat,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "heatmap",
            open: examples::heatmap::open,
            pointer: Pointer::Hover(300.0, 200.0),
        },
        Example {
            name: "box-violin",
            open: examples::box_violin::open,
            pointer: Pointer::Hover(400.0, 200.0),
        },
        Example {
            name: "network",
            open: examples::network::open,
            pointer: Pointer::Hover(410.0, 270.0),
        },
        Example {
            name: "lasso",
            open: examples::lasso::open,
            pointer: Pointer::Trace(&[
                (150.0, 110.0),
                (270.0, 100.0),
                (310.0, 210.0),
                (250.0, 300.0),
                (140.0, 280.0),
                (110.0, 190.0),
            ]),
        },
        Example {
            name: "cloud",
            open: examples::cloud::open,
            pointer: Pointer::Hover(400.0, 250.0),
        },
        Example {
            name: "legend",
            open: examples::legend::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "axes",
            open: examples::axes::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "edges",
            open: examples::edges::open,
            pointer: Pointer::Away,
        },
        Example {
            name: "benchmark-line",
            open: examples::benchmark::open,
            pointer: Pointer::Hover(420.0, 200.0),
        },
        Example {
            name: "benchmark-dots",
            open: examples::benchmark_dots::open,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "benchmark-roessler",
            open: examples::benchmark_dots::open_roessler,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "benchmark-crowd",
            open: examples::benchmark_dots::open_crowd,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "benchmark-roots",
            open: examples::benchmark_dots::open_roots,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "benchmark-heatmap",
            open: examples::benchmark_heatmap::open,
            pointer: Pointer::Hover(560.0, 300.0),
        },
        Example {
            name: "benchmark-heatmap-wide",
            open: examples::benchmark_heatmap::open_wide,
            pointer: Pointer::Hover(560.0, 300.0),
        },
    ]
}
