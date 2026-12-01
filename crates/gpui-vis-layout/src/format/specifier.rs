//! The format mini-language, after d3-format's `formatSpecifier.js`.

use std::{fmt, str::FromStr};

/// A parsed format specifier: `[[fill]align][sign][symbol][0][width][,][.precision][~][type]`.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::{Notation, Specifier};
///
/// let mut specifier: Specifier = "$,.2f".parse()?;
/// assert_eq!(specifier.notation, Notation::Fixed);
/// assert_eq!(specifier.precision, Some(2));
///
/// specifier.precision = Some(0);
/// assert_eq!(specifier.to_string(), " >-$,.0f");
/// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specifier {
    /// The character that pads the text to `width`.
    pub fill: char,
    /// Where the padding goes.
    pub align: Align,
    /// How the sign is shown.
    pub sign: Sign,
    /// A currency symbol or a radix prefix.
    pub symbol: Option<Symbol>,
    /// Pads with zeros after the sign. It overrides `fill` and `align`.
    pub zero: bool,
    /// The least number of characters in the text.
    pub width: Option<usize>,
    /// Groups thousands with commas.
    pub comma: bool,
    /// Digits after the decimal point, or significant digits, depending on `notation`.
    pub precision: Option<usize>,
    /// Drops trailing zeros after the decimal point.
    pub trim: bool,
    /// How the digits are laid out.
    pub notation: Notation,
}

/// Where a format puts its padding.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::{Align, Specifier};
///
/// let specifier: Specifier = "^9d".parse()?;
/// assert_eq!(specifier.align, Align::Center);
/// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// `<` pads on the right.
    Left,
    /// `>` pads on the left. This is the default.
    Right,
    /// `^` pads on both sides.
    Center,
    /// `=` pads between the sign or symbol and the digits.
    AfterSign,
}

/// How a format shows the sign of a number.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::{Sign, Specifier};
///
/// let specifier: Specifier = "+d".parse()?;
/// assert_eq!(specifier.sign, Sign::Plus);
/// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// `-` marks negative numbers only. This is the default.
    Minus,
    /// `+` marks positive numbers too.
    Plus,
    /// `(` wraps negative numbers in parentheses.
    Parentheses,
    /// A space stands where the minus of a negative number would.
    Space,
}

/// What a format puts before the digits.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::{Specifier, Symbol};
///
/// let specifier: Specifier = "#x".parse()?;
/// assert_eq!(specifier.symbol, Some(Symbol::Radix));
/// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol {
    /// `$` adds a dollar sign.
    Currency,
    /// `#` adds `0b`, `0o` or `0x` to binary, octal and hexadecimal text.
    Radix,
}

/// How a format lays out the digits of a number. Each variant names its type character.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::{Notation, Specifier};
///
/// let specifier: Specifier = ".3s".parse()?;
/// assert_eq!(specifier.notation, Notation::Prefix);
/// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notation {
    /// No type: `g` with a default precision of 12 and trailing zeros dropped.
    Shortest,
    /// `e`: exponent notation.
    Exponent,
    /// `f`: a fixed number of digits after the decimal point.
    Fixed,
    /// `g`: decimal or exponent notation, rounded to significant digits.
    General,
    /// `n`: `g` with grouped thousands.
    Grouped,
    /// `r`: decimal notation, rounded to significant digits.
    Rounded,
    /// `s`: decimal notation with an SI prefix, rounded to significant digits.
    Prefix,
    /// `%`: multiplied by 100, then fixed, with a percent sign.
    Percent,
    /// `p`: multiplied by 100, then rounded to significant digits, with a percent sign.
    RoundedPercent,
    /// `d`: rounded to a whole number.
    Decimal,
    /// `b`: a whole number in base 2.
    Binary,
    /// `o`: a whole number in base 8.
    Octal,
    /// `x`: a whole number in base 16, in lowercase.
    Hex,
    /// `X`: a whole number in base 16, in uppercase.
    UpperHex,
}

/// The error for text that is not a format specifier.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::format::Specifier;
///
/// let error = ".f".parse::<Specifier>().unwrap_err();
/// assert_eq!(error.to_string(), "invalid format: .f");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidSpecifier(String);

impl fmt::Display for InvalidSpecifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid format: {}", self.0)
    }
}

impl std::error::Error for InvalidSpecifier {}

impl Default for Specifier {
    fn default() -> Self {
        Self {
            fill: ' ',
            align: Align::Right,
            sign: Sign::Minus,
            symbol: None,
            zero: false,
            width: None,
            comma: false,
            precision: None,
            trim: false,
            notation: Notation::Shortest,
        }
    }
}

fn align_of(character: char) -> Option<Align> {
    Some(match character {
        '<' => Align::Left,
        '>' => Align::Right,
        '^' => Align::Center,
        '=' => Align::AfterSign,
        _ => return None,
    })
}

impl Notation {
    /// Returns the type character, or `None` for [`Notation::Shortest`].
    pub(super) fn character(self) -> Option<char> {
        Some(match self {
            Self::Shortest => return None,
            Self::Exponent => 'e',
            Self::Fixed => 'f',
            Self::General => 'g',
            Self::Grouped => 'n',
            Self::Rounded => 'r',
            Self::Prefix => 's',
            Self::Percent => '%',
            Self::RoundedPercent => 'p',
            Self::Decimal => 'd',
            Self::Binary => 'b',
            Self::Octal => 'o',
            Self::Hex => 'x',
            Self::UpperHex => 'X',
        })
    }

    fn of(character: char) -> Option<Self> {
        [
            Self::Exponent,
            Self::Fixed,
            Self::General,
            Self::Grouped,
            Self::Rounded,
            Self::Prefix,
            Self::Percent,
            Self::RoundedPercent,
            Self::Decimal,
            Self::Binary,
            Self::Octal,
            Self::Hex,
            Self::UpperHex,
        ]
        .into_iter()
        .find(|notation| notation.character() == Some(character))
    }
}

/// Takes the first character off `rest` if it is one of `wanted`.
fn accept(rest: &mut &[char], wanted: &str) -> Option<char> {
    let (first, tail) = rest.split_first()?;
    wanted.contains(*first).then(|| {
        *rest = tail;
        *first
    })
}

/// Takes leading digits off `rest`. Returns `None` without digits and `Some(None)` on overflow.
fn number(rest: &mut &[char]) -> Option<Option<usize>> {
    let digits: String = std::iter::from_fn(|| accept(rest, "0123456789")).collect();
    (!digits.is_empty()).then(|| digits.parse().ok())
}

impl FromStr for Specifier {
    type Err = InvalidSpecifier;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let invalid = || InvalidSpecifier(text.to_owned());
        let characters: Vec<char> = text.chars().collect();
        let mut specifier = Self::default();
        let mut rest = &characters[..];

        if let [fill, align, tail @ ..] = rest
            && let Some(align) = align_of(*align)
        {
            (specifier.fill, specifier.align, rest) = (*fill, align, tail);
        } else if let [align, tail @ ..] = rest
            && let Some(align) = align_of(*align)
        {
            (specifier.align, rest) = (align, tail);
        }

        specifier.sign = match accept(&mut rest, "+-( ") {
            Some('+') => Sign::Plus,
            Some('(') => Sign::Parentheses,
            Some(' ') => Sign::Space,
            _ => Sign::Minus,
        };
        specifier.symbol = match accept(&mut rest, "$#") {
            Some('$') => Some(Symbol::Currency),
            Some(_) => Some(Symbol::Radix),
            None => None,
        };
        specifier.zero = accept(&mut rest, "0").is_some();
        specifier.width = number(&mut rest)
            .map(|width| width.ok_or_else(invalid))
            .transpose()?;
        specifier.comma = accept(&mut rest, ",").is_some();
        if accept(&mut rest, ".").is_some() {
            specifier.precision = Some(number(&mut rest).flatten().ok_or_else(invalid)?);
        }
        specifier.trim = accept(&mut rest, "~").is_some();
        match rest {
            [] => {}
            [notation] => specifier.notation = Notation::of(*notation).ok_or_else(invalid)?,
            _ => return Err(invalid()),
        }
        Ok(specifier)
    }
}

impl fmt::Display for Specifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let align = match self.align {
            Align::Left => '<',
            Align::Right => '>',
            Align::Center => '^',
            Align::AfterSign => '=',
        };
        let sign = match self.sign {
            Sign::Minus => '-',
            Sign::Plus => '+',
            Sign::Parentheses => '(',
            Sign::Space => ' ',
        };
        write!(f, "{}{align}{sign}", self.fill)?;
        match self.symbol {
            Some(Symbol::Currency) => f.write_str("$")?,
            Some(Symbol::Radix) => f.write_str("#")?,
            None => {}
        }
        if self.zero {
            f.write_str("0")?;
        }
        if let Some(width) = self.width {
            write!(f, "{}", width.max(1))?;
        }
        if self.comma {
            f.write_str(",")?;
        }
        if let Some(precision) = self.precision {
            write!(f, ".{precision}")?;
        }
        if self.trim {
            f.write_str("~")?;
        }
        if let Some(notation) = self.notation.character() {
            write!(f, "{notation}")?;
        }
        Ok(())
    }
}
