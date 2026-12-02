//! Shape generators turn points into paths.
//!
//! Generators take positions, not data. Map each datum through its scales
//! first, then pass the points here.

pub(crate) mod arc;
mod area;
mod curve;
mod difference;
mod line;
mod link;
mod merge;
mod pie;
mod polar;
mod sector;
mod stack;
mod symbol;
mod thin;

pub use area::{area, area_between};
pub use curve::Curve;
pub use difference::{Difference, difference};
pub use line::line;
pub use link::{Link, link};
pub use merge::merged;
pub use pie::{Pie, Slice};
pub use polar::polar;
pub use sector::Sector;
pub use stack::{Stack, StackOffset, StackOrder};
pub use symbol::Symbol;
pub use thin::thinned;
