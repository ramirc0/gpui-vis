//! JavaScript number semantics that the d3 ports depend on.
//!
//! The text functions take a magnitude: a value that is not negative and not
//! NaN. d3-format strips the sign before it formats.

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

/// Returns the smaller number, or NaN if either is NaN, as `Math.min`. `f64::min` drops a NaN.
pub(crate) fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Returns the larger number, or NaN if either is NaN, as `Math.max`. `f64::max` drops a NaN.
pub(crate) fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// Returns ten to the power `exponent`, correctly rounded as `Math.pow(10, exponent)` is. `powi` can be one step off.
pub(crate) fn power_of_ten(exponent: i32) -> f64 {
    format!("1e{exponent}")
        .parse()
        .expect("exponent notation is a number")
}

/// Returns the decimal digits of `magnitude` and its power-of-ten exponent, so `1500` is `("15", 3)`.
///
/// With `fraction_digits`, the digits are rounded to that many after the
/// first, ties upward. Without, they are the fewest that read back as the
/// same number. `magnitude` must be finite.
pub(crate) fn scientific(magnitude: f64, fraction_digits: Option<usize>) -> (String, i32) {
    let text = match fraction_digits {
        None => format!("{magnitude:e}"),
        Some(digits) => {
            let one_more = format!("{magnitude:.*e}", digits + 1);
            let exact = format!("{magnitude:.767e}");
            let is_tie = is_tie(mantissa_of(&one_more), mantissa_of(&exact));
            format!("{:.digits$e}", past_tie(magnitude, is_tie))
        }
    };
    let (mantissa, exponent) = text
        .split_once('e')
        .expect("exponent notation contains an e");
    let exponent = exponent.parse().expect("an integer exponent");
    (mantissa.replace('.', ""), exponent)
}

fn mantissa_of(exponent_notation: &str) -> &str {
    exponent_notation
        .split_once('e')
        .map_or(exponent_notation, |(mantissa, _)| mantissa)
}

/// Returns whether a value sits halfway between two shorter decimals.
///
/// `one_more` is the value rounded to one digit past the target, and `exact` is its full expansion.
fn is_tie(one_more: &str, exact: &str) -> bool {
    one_more.ends_with('5')
        && exact
            .strip_prefix(one_more)
            .is_some_and(|rest| rest.bytes().all(|byte| byte == b'0'))
}

/// Rust rounds a decimal tie to even. JavaScript rounds it up. One step up settles a tie upward.
fn past_tie(magnitude: f64, is_tie: bool) -> f64 {
    if is_tie {
        magnitude.next_up()
    } else {
        magnitude
    }
}

/// Formats as `Number.prototype.toString`.
pub(crate) fn to_string(magnitude: f64) -> String {
    if magnitude.is_nan() {
        return "NaN".into();
    } else if magnitude.is_infinite() {
        return "Infinity".into();
    } else if magnitude == 0.0 {
        return "0".into();
    }
    let (digits, exponent) = scientific(magnitude, None);
    if (-6..21).contains(&exponent) {
        positional(&digits, exponent)
    } else {
        exponential(&digits, exponent)
    }
}

/// Formats as `Number.prototype.toFixed`.
pub(crate) fn to_fixed(magnitude: f64, fraction_digits: usize) -> String {
    if !magnitude.is_finite() || magnitude >= 1e21 {
        return to_string(magnitude);
    }
    let one_more = format!("{magnitude:.*}", fraction_digits + 1);
    let is_tie = is_tie(&one_more, &format!("{magnitude:.1074}"));
    format!("{:.fraction_digits$}", past_tie(magnitude, is_tie))
}

/// Formats as `Number.prototype.toExponential`.
pub(crate) fn to_exponential(magnitude: f64, fraction_digits: usize) -> String {
    if !magnitude.is_finite() {
        return to_string(magnitude);
    }
    let (digits, exponent) = scientific(magnitude, Some(fraction_digits));
    exponential(&digits, exponent)
}

/// Formats as `Number.prototype.toPrecision`. `significant_digits` must be at least one.
pub(crate) fn to_precision(magnitude: f64, significant_digits: usize) -> String {
    if !magnitude.is_finite() {
        return to_string(magnitude);
    }
    let (digits, exponent) = scientific(magnitude, Some(significant_digits - 1));
    if exponent < -6 || exponent >= significant_digits as i32 {
        exponential(&digits, exponent)
    } else {
        positional(&digits, exponent)
    }
}

/// Formats a whole number in base 2, 8 or 16, as `Number.prototype.toString(radix)`.
pub(crate) fn to_radix(whole: f64, radix: u32) -> String {
    if !whole.is_finite() {
        return to_string(whole);
    }
    let mut rest = whole;
    let mut digits = Vec::new();
    loop {
        let digit = (rest % f64::from(radix)) as u32;
        digits.push(char::from_digit(digit, radix).expect("a digit below the radix"));
        rest = (rest / f64::from(radix)).floor();
        if rest == 0.0 {
            return digits.iter().rev().collect();
        }
    }
}

/// Lays out digits without an exponent, such as `("15", 3)` as `1500` and `("15", -2)` as `0.015`.
pub(crate) fn positional(digits: &str, exponent: i32) -> String {
    let whole_digits = exponent + 1;
    if whole_digits <= 0 {
        format!("0.{}{digits}", "0".repeat(-whole_digits as usize))
    } else if digits.len() <= whole_digits as usize {
        format!(
            "{digits}{}",
            "0".repeat(whole_digits as usize - digits.len())
        )
    } else {
        let (whole, fraction) = digits.split_at(whole_digits as usize);
        format!("{whole}.{fraction}")
    }
}

fn exponential(digits: &str, exponent: i32) -> String {
    let (first, rest) = digits.split_at(1);
    let point = if rest.is_empty() { "" } else { "." };
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{first}{point}{rest}e{sign}{}", exponent.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_fixed_breaks_exact_ties_upward() {
        assert_eq!(to_fixed(0.5, 0), "1");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(0.15, 1), "0.1");
        assert_eq!(to_fixed(1e21, 2), "1e+21");
    }

    #[test]
    fn to_exponential_breaks_exact_ties_upward() {
        assert_eq!(to_exponential(2.5, 0), "3e+0");
        assert_eq!(to_exponential(0.15, 0), "1e-1");
        assert_eq!(to_exponential(1250.0, 1), "1.3e+3");
        assert_eq!(to_exponential(0.0, 2), "0.00e+0");
    }

    #[test]
    fn to_precision_switches_to_exponent_notation_as_javascript_does() {
        assert_eq!(to_precision(0.000001, 2), "0.0000010");
        assert_eq!(to_precision(0.0000001, 2), "1.0e-7");
        assert_eq!(to_precision(123456.0, 2), "1.2e+5");
        assert_eq!(to_precision(0.0, 3), "0.00");
        assert_eq!(to_precision(25.0, 1), "3e+1");
    }

    #[test]
    fn to_string_matches_javascript() {
        assert_eq!(to_string(1e21), "1e+21");
        assert_eq!(to_string(123456789012345680000.0), "123456789012345680000");
        assert_eq!(to_string(0.000001), "0.000001");
        assert_eq!(to_string(0.0000001), "1e-7");
        assert_eq!(to_string(1.5), "1.5");
        assert_eq!(to_string(1.25e-9), "1.25e-9");
    }

    #[test]
    fn to_radix_handles_values_beyond_u64() {
        assert_eq!(to_radix(255.0, 16), "ff");
        assert_eq!(to_radix(0.0, 2), "0");
        assert_eq!(to_radix(2f64.powi(70), 16), format!("4{}", "0".repeat(17)));
    }
}
