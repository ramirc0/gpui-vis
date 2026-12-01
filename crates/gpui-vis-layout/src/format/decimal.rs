//! Digit layouts, after d3-format's `formatDecimal.js`, `formatRounded.js`,
//! `formatPrefixAuto.js`, `formatTrim.js` and `formatGroup.js`.

use crate::javascript;

/// Returns the digits and power-of-ten exponent of `magnitude`, or `None` for zero and non-finite input.
///
/// A `significant` of zero or `None` asks for the fewest digits that read back as the same number.
pub(super) fn parts(magnitude: f64, significant: Option<usize>) -> Option<(String, i32)> {
    let fraction_digits = significant
        .filter(|&digits| digits > 0)
        .map(|digits| digits - 1);
    (magnitude.is_finite() && magnitude != 0.0)
        .then(|| javascript::scientific(magnitude, fraction_digits))
}

/// Returns the power-of-ten exponent of `value`, as d3-format's `exponent.js`.
pub(super) fn exponent(value: f64) -> Option<i32> {
    parts(value.abs(), None).map(|(_, exponent)| exponent)
}

/// Returns the exponent of the SI prefix for a number with this power-of-ten exponent.
pub(super) fn prefix_exponent(exponent: i32) -> i32 {
    exponent.div_euclid(3).clamp(-8, 8) * 3
}

/// Rounds to a whole number and writes every digit.
pub(super) fn whole(magnitude: f64) -> String {
    let rounded = javascript::round(magnitude);
    match parts(rounded, None) {
        Some((digits, exponent)) => javascript::positional(&digits, exponent),
        None => javascript::to_string(rounded),
    }
}

/// Rounds to `significant` digits and writes them without an exponent.
pub(super) fn rounded(magnitude: f64, significant: usize) -> String {
    match parts(magnitude, Some(significant)) {
        Some((digits, exponent)) => javascript::positional(&digits, exponent),
        None => javascript::to_string(magnitude),
    }
}

/// Rounds to `significant` digits and scales to an SI prefix. Returns the text and the prefix's exponent.
pub(super) fn with_prefix(magnitude: f64, significant: usize) -> (String, Option<i32>) {
    let Some((digits, exponent)) = parts(magnitude, Some(significant)) else {
        return (javascript::to_precision(magnitude, significant), None);
    };
    let prefix = prefix_exponent(exponent);
    let whole_digits = exponent - prefix + 1;
    let text = if whole_digits > 0 {
        javascript::positional(&digits, whole_digits - 1)
    } else {
        // Less than one of the smallest prefix. The digits kept are those the precision still covers.
        let kept = (significant as i32 + whole_digits - 1).max(0) as usize;
        let digits = parts(magnitude, Some(kept)).map_or(digits, |(digits, _)| digits);
        javascript::positional(&digits, whole_digits - 1)
    };
    (text, Some(prefix))
}

/// Drops insignificant zeros after the decimal point, so `1.2000k` becomes `1.2k`.
pub(super) fn trimmed(text: &str) -> String {
    let (mut cut_from, mut cut_to) = (None, 0);
    let mut seen_point = false;
    for (index, byte) in text.bytes().enumerate().skip(1) {
        match byte {
            b'.' => {
                seen_point = true;
                (cut_from, cut_to) = (Some(index), index);
            }
            b'0' => {
                if seen_point && cut_from.is_none() {
                    cut_from = Some(index);
                }
                cut_to = index;
            }
            b'1'..=b'9' => {
                if seen_point {
                    cut_from = None;
                }
            }
            _ => break,
        }
    }
    match cut_from {
        Some(from) => format!("{}{}", &text[..from], &text[cut_to + 1..]),
        None => text.to_owned(),
    }
}

/// Groups `digits` in threes from the right, keeping at most `width` characters.
pub(super) fn grouped(digits: &str, width: usize) -> String {
    let mut groups = Vec::new();
    let (mut end, mut size, mut length) = (digits.len(), 3, 0);
    while end > 0 {
        if length + size + 1 > width {
            size = width.saturating_sub(length).max(1);
        }
        let start = end.saturating_sub(size);
        groups.push(&digits[start..end]);
        end = start;
        length += size + 1;
        if length > width {
            break;
        }
        size = 3;
    }
    groups.reverse();
    groups.join(",")
}
