//! A number format that suits a set of ticks, after d3-scale's `tickFormat.js`.

use super::tick_step;
use crate::format::{
    Format, Notation, Specifier, precision_fixed, precision_prefix, precision_round,
};

/// Returns a format for the ticks that [`ticks`](super::ticks) gives for the same arguments.
///
/// A specifier without a precision gets the one that tells adjacent ticks
/// apart. A specifier with a precision is used as it is.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::tick_format;
///
/// let percent = tick_format(0.0, 1.0, 20.0, "%".parse()?);
/// assert_eq!(percent.text(0.25), "25%");
///
/// let short = tick_format(0.0, 2e6, 4.0, "s".parse()?);
/// assert_eq!(short.text(1.5e6), "1.5M");
/// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
/// ```
pub fn tick_format(start: f64, stop: f64, count: f64, mut specifier: Specifier) -> Format {
    let step = tick_step(start, stop, count);
    let largest = start.abs().max(stop.abs());
    let suited = match specifier.notation {
        Notation::Prefix => precision_prefix(step, largest),
        Notation::Exponent => precision_round(step, largest).map(|digits| digits - 1),
        Notation::Shortest | Notation::General | Notation::RoundedPercent | Notation::Rounded => {
            precision_round(step, largest)
        }
        Notation::Fixed => precision_fixed(step),
        Notation::Percent => precision_fixed(step).map(|digits| digits.saturating_sub(2)),
        _ => None,
    };
    specifier.precision = specifier.precision.or(suited);
    if specifier.notation == Notation::Prefix {
        Format::prefixed(specifier, largest)
    } else {
        Format::new(specifier)
    }
}
