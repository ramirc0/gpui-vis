//! Round tick values for an interval, after d3-array's `ticks.js` and `nice.js`.

use crate::javascript;

/// Returns the first tick index, the last tick index and the increment.
///
/// A negative increment is the negated inverse of the step. Storing `-10`
/// for a step of `0.1` keeps tick values exact, because `3 / 10` is the
/// closest double to `0.3` and `3 * 0.1` is not.
fn tick_spec(start: f64, stop: f64, count: f64) -> (f64, f64, f64) {
    let step = (stop - start)
        / if count.is_nan() {
            count
        } else {
            count.max(0.0)
        };
    let power = step.log10().floor();
    let error = step / 10f64.powf(power);
    let factor = if error >= 50f64.sqrt() {
        10.0
    } else if error >= 10f64.sqrt() {
        5.0
    } else if error >= 2f64.sqrt() {
        2.0
    } else {
        1.0
    };
    let (mut first, mut last, increment);
    if power < 0.0 {
        let inverse = 10f64.powf(-power) / factor;
        first = javascript::round(start * inverse);
        last = javascript::round(stop * inverse);
        if first / inverse < start {
            first += 1.0;
        }
        if last / inverse > stop {
            last -= 1.0;
        }
        increment = -inverse;
    } else {
        increment = 10f64.powf(power) * factor;
        first = javascript::round(start / increment);
        last = javascript::round(stop / increment);
        if first * increment < start {
            first += 1.0;
        }
        if last * increment > stop {
            last -= 1.0;
        }
    }
    if last < first && (0.5..2.0).contains(&count) {
        return tick_spec(start, stop, count * 2.0);
    }
    (first, last, increment)
}

/// Returns about `count + 1` round values between `start` and `stop`, both inclusive.
///
/// Each value is a power of ten times 1, 2 or 5. The values descend when
/// `stop` is less than `start`. The result is empty when `count` is not
/// positive or any argument is NaN.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::ticks;
///
/// assert_eq!(ticks(0.0, 1.0, 5.0), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
/// ```
pub fn ticks(start: f64, stop: f64, count: f64) -> Vec<f64> {
    if count.is_nan() || count <= 0.0 {
        return Vec::new();
    }
    if start == stop {
        return vec![start];
    }
    let reverse = stop < start;
    let (first, last, increment) = if reverse {
        tick_spec(stop, start, count)
    } else {
        tick_spec(start, stop, count)
    };
    if first.is_nan() || last.is_nan() || last < first {
        return Vec::new();
    }
    let length = (last - first + 1.0) as usize;
    (0..length)
        .map(|i| {
            let index = if reverse {
                last - i as f64
            } else {
                first + i as f64
            };
            if increment < 0.0 {
                index / -increment
            } else {
                index * increment
            }
        })
        .collect()
}

/// Returns the increment [`ticks`] would use between `start` and `stop`.
///
/// A negative result is the negated inverse of the step, so `-10` means a
/// step of `0.1`. `start` must not exceed `stop`.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::tick_increment;
///
/// assert_eq!(tick_increment(0.0, 100.0, 10.0), 10.0);
/// assert_eq!(tick_increment(0.0, 1.0, 10.0), -10.0);
/// ```
pub fn tick_increment(start: f64, stop: f64, count: f64) -> f64 {
    tick_spec(start, stop, count).2
}

/// Returns the difference between adjacent values of [`ticks`].
///
/// The step is negative when `stop` is less than `start`.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::tick_step;
///
/// assert_eq!(tick_step(0.0, 1.0, 10.0), 0.1);
/// assert_eq!(tick_step(1.0, 0.0, 10.0), -0.1);
/// ```
pub fn tick_step(start: f64, stop: f64, count: f64) -> f64 {
    let reverse = stop < start;
    let increment = if reverse {
        tick_increment(stop, start, count)
    } else {
        tick_increment(start, stop, count)
    };
    let step = if increment < 0.0 {
        1.0 / -increment
    } else {
        increment
    };
    if reverse { -step } else { step }
}

/// Widens `start` and `stop` to the nearest multiples of the tick step for `count`.
///
/// The result covers the input interval. It is returned unchanged when no
/// finite, nonzero step exists.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::nice;
///
/// assert_eq!(nice(0.132, 0.876, 10.0), (0.1, 0.9));
/// ```
pub fn nice(mut start: f64, mut stop: f64, count: f64) -> (f64, f64) {
    let mut previous = None;
    loop {
        let step = tick_increment(start, stop, count);
        if Some(step) == previous || step == 0.0 || !step.is_finite() {
            return (start, stop);
        }
        if step > 0.0 {
            let first = (start / step).ceil();
            let last = (stop / step).floor();
            start = (first - f64::from(first * step > start)) * step;
            stop = (last + f64::from(last * step < stop)) * step;
        } else {
            let inverse = -step;
            let first = (start * inverse).ceil();
            let last = (stop * inverse).floor();
            start = (first - f64::from(first / inverse > start)) / inverse;
            stop = (last + f64::from(last / inverse < stop)) / inverse;
        }
        previous = Some(step);
    }
}
