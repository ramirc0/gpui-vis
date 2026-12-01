//! Number formatting for labels, after d3-format.
//!
//! A [`Format`] is built from a specifier such as `",.2f"` or `".3s"`. The
//! locale is fixed: a comma groups thousands, a dollar sign marks currency and
//! U+2212 is the minus sign.

mod decimal;
mod precision;
mod specifier;

use std::{fmt, str::FromStr};

pub use precision::{precision_fixed, precision_prefix, precision_round};
pub use specifier::{Align, InvalidSpecifier, Notation, Sign, Specifier, Symbol};

use crate::javascript;

const MINUS: char = '\u{2212}';
const PREFIXES: [&str; 17] = [
    "y", "z", "a", "f", "p", "n", "µ", "m", "", "k", "M", "G", "T", "P", "E", "Z", "Y",
];

fn prefix_for(exponent: i32) -> &'static str {
    PREFIXES[(8 + exponent / 3) as usize]
}

/// Turns numbers into text, as one specifier describes.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::Format;
///
/// let dollars: Format = "$,.2f".parse()?;
/// assert_eq!(dollars.text(1234.5), "$1,234.50");
///
/// let short: Format = ".3s".parse()?;
/// assert_eq!(short.text(1_500_000.0), "1.50M");
/// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Format {
    specifier: Specifier,
    /// The exponent of the one SI prefix that every number is scaled to.
    fixed_prefix: Option<i32>,
}

impl Format {
    /// Creates a format from a parsed specifier.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::format::{Format, Notation, Specifier};
    ///
    /// let specifier = Specifier { notation: Notation::Percent, precision: Some(0), ..Specifier::default() };
    /// assert_eq!(Format::new(specifier).text(0.25), "25%");
    /// ```
    pub fn new(specifier: Specifier) -> Self {
        Self {
            specifier,
            fixed_prefix: None,
        }
    }

    /// Creates a format that gives every number the SI prefix that suits `reference`.
    ///
    /// The precision counts digits after the decimal point, and the
    /// specifier's notation is ignored. A reference of zero, or one that is
    /// not finite, selects no prefix.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::format::Format;
    ///
    /// let millions = Format::prefixed(",.1s".parse()?, 1e6);
    /// assert_eq!(millions.text(2_500_000.0), "2.5M");
    /// assert_eq!(millions.text(250_000.0), "0.3M");
    /// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
    /// ```
    pub fn prefixed(specifier: Specifier, reference: f64) -> Self {
        Self {
            specifier: Specifier {
                notation: Notation::Fixed,
                ..specifier
            },
            fixed_prefix: Some(decimal::exponent(reference).map_or(0, decimal::prefix_exponent)),
        }
    }

    /// Returns `value` as text.
    ///
    /// NaN gives `NaN`, and an infinite value gives `Infinity` with its sign.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::format::Format;
    ///
    /// let change: Format = "+.1%".parse()?;
    /// assert_eq!(change.text(0.123), "+12.3%");
    /// assert_eq!(change.text(-0.05), "\u{2212}5.0%");
    /// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
    /// ```
    pub fn text(&self, value: f64) -> String {
        let Specifier {
            sign,
            symbol,
            width,
            ..
        } = self.specifier;
        let (notation, comma) = match self.specifier.notation {
            Notation::Grouped => (Notation::General, true),
            Notation::Shortest => (Notation::General, self.specifier.comma),
            other => (other, self.specifier.comma),
        };
        let trim = self.specifier.trim || self.specifier.notation == Notation::Shortest;
        let (zero, fill, align) = if self.specifier.zero
            || (self.specifier.fill, self.specifier.align) == ('0', Align::AfterSign)
        {
            (true, '0', Align::AfterSign)
        } else {
            (false, self.specifier.fill, self.specifier.align)
        };
        let significant = matches!(
            notation,
            Notation::General | Notation::RoundedPercent | Notation::Rounded | Notation::Prefix
        );
        let precision = match self.specifier.precision {
            None if self.specifier.notation == Notation::Shortest => 12,
            None => 6,
            Some(precision) if significant => precision.clamp(1, 21),
            Some(precision) => precision.min(20),
        };

        let scaled = match self.fixed_prefix {
            Some(exponent) => value * javascript::power_of_ten(-exponent),
            None => value,
        };
        let magnitude = scaled.abs();
        let mut prefix_exponent = self.fixed_prefix;
        let mut body = if scaled.is_nan() {
            "NaN".to_owned()
        } else {
            match notation {
                Notation::Percent => javascript::to_fixed(magnitude * 100.0, precision),
                Notation::Fixed => javascript::to_fixed(magnitude, precision),
                Notation::Exponent => javascript::to_exponential(magnitude, precision),
                Notation::General | Notation::Grouped | Notation::Shortest => {
                    javascript::to_precision(magnitude, precision)
                }
                Notation::RoundedPercent => decimal::rounded(magnitude * 100.0, precision),
                Notation::Rounded => decimal::rounded(magnitude, precision),
                Notation::Prefix => {
                    let text;
                    (text, prefix_exponent) = decimal::with_prefix(magnitude, precision);
                    text
                }
                Notation::Decimal => decimal::whole(magnitude),
                Notation::Binary => javascript::to_radix(javascript::round(magnitude), 2),
                Notation::Octal => javascript::to_radix(javascript::round(magnitude), 8),
                Notation::Hex => javascript::to_radix(javascript::round(magnitude), 16),
                Notation::UpperHex => {
                    javascript::to_radix(javascript::round(magnitude), 16).to_uppercase()
                }
            }
        };
        if trim {
            body = decimal::trimmed(&body);
        }

        let rounds_to_zero = body.parse() == Ok(0.0);
        let negative = scaled.is_sign_negative()
            && !scaled.is_nan()
            && !(rounds_to_zero && sign != Sign::Plus);

        let mut before = String::new();
        match (negative, sign) {
            (true, Sign::Parentheses) => before.push('('),
            (true, _) => before.push(MINUS),
            (false, Sign::Plus) => before.push('+'),
            (false, Sign::Space) => before.push(' '),
            (false, Sign::Minus | Sign::Parentheses) => {}
        }
        match (symbol, notation.character()) {
            (Some(Symbol::Currency), _) => before.push('$'),
            (Some(Symbol::Radix), Some(radix @ ('b' | 'o' | 'x' | 'X'))) => {
                before.push('0');
                before.push(radix.to_ascii_lowercase());
            }
            _ => {}
        }

        let mut after = String::new();
        if scaled.is_finite()
            && let Some(exponent) = prefix_exponent
        {
            after.push_str(prefix_for(exponent));
        }
        if matches!(notation, Notation::Percent | Notation::RoundedPercent)
            && symbol != Some(Symbol::Currency)
        {
            after.push('%');
        }
        if negative && sign == Sign::Parentheses {
            after.push(')');
        }

        // Only the leading digits can be grouped. The fraction or exponent joins the suffix.
        let has_tail = !matches!(
            notation,
            Notation::Binary | Notation::Octal | Notation::Hex | Notation::UpperHex
        );
        if has_tail && let Some(end) = body.find(|character: char| !character.is_ascii_digit()) {
            after.insert_str(0, &body[end..]);
            body.truncate(end);
        }

        if comma && !zero {
            body = decimal::grouped(&body, usize::MAX);
        }
        let length = before.chars().count() + body.len() + after.chars().count();
        let mut padding = String::from(fill).repeat(width.unwrap_or(0).saturating_sub(length));
        if comma && zero {
            let width = if padding.is_empty() {
                usize::MAX
            } else {
                width.unwrap_or(0).saturating_sub(after.chars().count())
            };
            body = decimal::grouped(&format!("{padding}{body}"), width);
            padding.clear();
        }

        match align {
            Align::Left => format!("{before}{body}{after}{padding}"),
            Align::AfterSign => format!("{before}{padding}{body}{after}"),
            Align::Center => {
                let (left, right) = padding.split_at(padding.chars().count() / 2 * fill.len_utf8());
                format!("{left}{before}{body}{after}{right}")
            }
            Align::Right => format!("{padding}{before}{body}{after}"),
        }
    }
}

impl From<Specifier> for Format {
    fn from(specifier: Specifier) -> Self {
        Self::new(specifier)
    }
}

impl FromStr for Format {
    type Err = InvalidSpecifier;

    fn from_str(specifier: &str) -> Result<Self, Self::Err> {
        specifier.parse().map(Self::new)
    }
}

/// Writes the normalized specifier.
impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.specifier.fmt(f)
    }
}
