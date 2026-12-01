//! Precisions that suit a tick step, after d3-format's `precisionFixed.js`,
//! `precisionPrefix.js` and `precisionRound.js`.

use super::decimal::{exponent, prefix_exponent};

/// Returns the digits after the decimal point that tell values `step` apart in fixed notation.
///
/// Returns `None` when `step` is zero or not finite.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::precision_fixed;
///
/// assert_eq!(precision_fixed(0.5), Some(1));
/// assert_eq!(precision_fixed(20.0), Some(0));
/// ```
pub fn precision_fixed(step: f64) -> Option<usize> {
    Some((-exponent(step)?).max(0) as usize)
}

/// Returns the digits after the decimal point that tell values `step` apart under the SI prefix of `value`.
///
/// Returns `None` when `step` or `value` is zero or not finite.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::precision_prefix;
///
/// // Steps of 0.1 M need one decimal: 1.1M, 1.2M.
/// assert_eq!(precision_prefix(1e5, 1.3e6), Some(1));
/// ```
pub fn precision_prefix(step: f64, value: f64) -> Option<usize> {
    Some((prefix_exponent(exponent(value)?) - exponent(step)?).max(0) as usize)
}

/// Returns the significant digits that tell values `step` apart, up to a largest magnitude of `max`.
///
/// Returns `None` when `step` is zero or not finite, or when `max` does not exceed it.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::precision_round;
///
/// // 1.00 and 1.01 need three digits.
/// assert_eq!(precision_round(0.01, 1.01), Some(3));
/// ```
pub fn precision_round(step: f64, max: f64) -> Option<usize> {
    let step = step.abs();
    let largest = exponent(max.abs() - step)?;
    Some((largest - exponent(step)?).max(0) as usize + 1)
}
