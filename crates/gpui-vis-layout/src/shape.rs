//! Shape generators turn points into paths.
//!
//! Generators take positions, not data. Map each datum through its scales
//! first, then pass the points here.

mod area;
mod curve;
mod line;
mod polar;
mod stack;

pub use area::{area, area_between};
pub use curve::Curve;
pub use line::line;
pub use polar::polar;
pub use stack::{Stack, StackOffset, StackOrder};
