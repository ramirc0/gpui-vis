//! Example charts for gpui-vis.
//!
//! The windowed gallery and the screenshot tool both list their pages from [`examples`].

pub mod data;
pub mod examples;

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
    /// A pointer position, relative to the page, for a second screenshot that shows hover.
    pub hover: Option<(f32, f32)>,
}

/// Returns every gallery page, in display order.
pub fn examples() -> Vec<Example> {
    vec![
        Example {
            name: "line",
            open: examples::line::open,
            hover: Some((420.0, 200.0)),
        },
        Example {
            name: "area",
            open: examples::area::open,
            hover: None,
        },
        Example {
            name: "curves",
            open: examples::curves::open,
            hover: None,
        },
        Example {
            name: "radial",
            open: examples::radial::open,
            hover: None,
        },
        Example {
            name: "radar",
            open: examples::radar::open,
            hover: None,
        },
        Example {
            name: "axes",
            open: examples::axes::open,
            hover: None,
        },
        Example {
            name: "edges",
            open: examples::edges::open,
            hover: None,
        },
    ]
}
