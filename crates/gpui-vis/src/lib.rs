//! Low-level visualization components for GPUI.
//!
//! A chart is one element and one closure. The closure receives a [`Frame`],
//! builds scales from the frame's size, and draws.
//!
//! ```no_run
//! use gpui_vis::{Curve, Margin, Stroke, axis, chart, scale, shape};
//!
//! let closes = [93.2, 95.4, 98.8, 99.9, 99.5];
//! let element = chart(move |frame| {
//!     let margin = Margin { top: 16.0, right: 16.0, bottom: 36.0, left: 48.0 };
//!     let mut plot = frame.inset(margin);
//!     let x = scale::Linear::new([0.0, 4.0], plot.x_range());
//!     let y = scale::Linear::new(closes, plot.y_range()).nice();
//!     let points = closes.iter().enumerate().map(|(day, close)| (x.at(day as f64), y.at(*close)));
//!
//!     plot.stroke(shape::line(points, Curve::Linear), Stroke::new(gpui::blue()).width(2.0));
//!     plot.draw(axis::bottom(&x));
//!     plot.draw(axis::left(&y).title("Close"));
//! });
//! ```

mod annotation;
pub mod axis;
pub mod brush;
mod chart;
mod frame;
mod gesture;
pub mod grid;
mod label;
pub mod lasso;
mod legend;
pub mod palette;
mod path_cache;
pub mod raster;
mod series;
mod stroke;
mod theme;
mod xy_chart;
pub mod zoom;

pub use annotation::Annotation;
pub use chart::{Chart, chart};
pub use frame::{Draw, Frame, Margin};
pub use gesture::Drag;
pub use gpui_vis_layout::search::{PointGrid, nearest, nearest_point};
pub use gpui_vis_layout::shape::Curve;
pub use gpui_vis_layout::{
    bin, chord, cloud, delaunay, format, hierarchy, jiff, sankey, scale, shape, stats,
};
pub use kurbo::{self, BezPath, Circle, Line, Point, Rect, RoundedRect, Shape};
pub use label::Label;
pub use legend::{Legend, Swatch};
pub use raster::Raster;
pub use series::{Series, XValue};
pub use stroke::Stroke;
pub use theme::Theme;
pub use xy_chart::XyChart;

/// Compiles the code blocks of the README.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct Readme;
