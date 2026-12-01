//! JavaScript number semantics that the d3 ports depend on.

/// Rounds to the nearest integer, with ties toward positive infinity, as `Math.round`.
///
/// `f64::round` breaks ties away from zero instead, so `-2.5` differs.
pub(crate) fn round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}
