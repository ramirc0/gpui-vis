//! Shape generators turn points into paths.
//!
//! Generators take positions, not data. Map each datum through its scales
//! first, then pass the points here.

mod curve;
mod line;

pub use curve::Curve;
pub use line::line;
