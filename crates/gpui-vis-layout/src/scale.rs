//! Scales map data values to positions, and positions back to values.

mod ticks;

pub use ticks::{nice, tick_increment, tick_step, ticks};
