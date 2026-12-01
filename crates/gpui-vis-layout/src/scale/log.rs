//! The log scale, after d3-scale's `log.js`.

use std::f64::consts::E;

use super::{
    continuous::{Transform, Transformed},
    ticks,
};
use crate::{
    format::{Format, Notation, Specifier},
    javascript,
};

/// Maps a positive or a negative numeric domain to positions with a logarithm.
///
/// The domain must not contain or cross zero. Zero and values on the other side
/// of it have no position. The base is ten until [`Log::base`] sets it. The base
/// changes the ticks and [`nice`](Log::nice), not the positions.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::scale::Log;
///
/// let x = Log::new([1.0, 100.0], (0.0, 300.0));
/// assert_eq!(x.at(10.0), 150.0);
/// assert!(x.at(0.0).is_nan());
/// assert!(x.at(-5.0).is_nan());
/// ```
pub type Log = Transformed<Logarithm>;

/// The transform of a [`Log`] scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Logarithm {
    base: f64,
}

impl Default for Logarithm {
    fn default() -> Self {
        Self { base: 10.0 }
    }
}

impl Logarithm {
    /// Returns the logarithm of `value` in this base. A negative domain mirrors the function.
    fn log(&self, value: f64, domain: (f64, f64)) -> f64 {
        if domain.0 < 0.0 {
            return -self.log(-value, (1.0, 1.0));
        }
        if self.base == E {
            value.ln()
        } else if self.base == 10.0 {
            value.log10()
        } else if self.base == 2.0 {
            value.log2()
        } else {
            value.ln() / self.base.ln()
        }
    }

    /// Returns the base raised to `exponent`. A negative domain mirrors the function.
    fn power(&self, exponent: f64, domain: (f64, f64)) -> f64 {
        if domain.0 < 0.0 {
            return -self.power(-exponent, (1.0, 1.0));
        }
        if self.base == 10.0 {
            // Parsing gives the closest double, and `powf` does not. Ticks such as 0.001 stay exact.
            if exponent.is_finite() {
                format!("1e{exponent}").parse().unwrap_or(f64::NAN)
            } else if exponent < 0.0 {
                0.0
            } else {
                exponent
            }
        } else if self.base == E {
            exponent.exp()
        } else {
            self.base.powf(exponent)
        }
    }

    fn tick_values(&self, domain: (f64, f64), count: usize) -> Vec<f64> {
        let (start, stop) = domain;
        let count = count as f64;
        let (mut low, mut high) = (self.log(start, domain), self.log(stop, domain));
        if (high - low).is_nan() {
            return Vec::new();
        }
        let fits_every_multiple = self.base.fract() == 0.0 && high - low < count;
        if !fits_every_multiple {
            return ticks(low, high, (high - low).min(count))
                .into_iter()
                .map(|exponent| self.power(exponent, domain))
                .collect();
        }
        (low, high) = (low.floor(), high.ceil());
        let mut values = Vec::new();
        let digits = self.base as i64;
        let mut exponent = low;
        while exponent <= high {
            let ascending = 1..digits;
            let multiples: Vec<i64> = if start > 0.0 {
                ascending.collect()
            } else {
                ascending.rev().collect()
            };
            for multiple in multiples {
                let multiple = multiple as f64;
                // Dividing by a whole power keeps ticks such as 0.3 exact. Multiplying by 0.1 does not.
                let divides = if start > 0.0 {
                    exponent < 0.0
                } else {
                    exponent > 0.0
                };
                let value = if divides {
                    multiple / self.power(-exponent, domain)
                } else {
                    multiple * self.power(exponent, domain)
                };
                if value < start {
                    continue;
                }
                if value > stop {
                    break;
                }
                values.push(value);
            }
            exponent += 1.0;
        }
        if (values.len() * 2) as f64 >= count {
            values
        } else {
            ticks(start, stop, count)
        }
    }

    /// Returns a function that labels a tick, or leaves it empty to keep about `count` labels.
    fn tick_format(
        self,
        domain: (f64, f64),
        count: f64,
        mut specifier: Specifier,
    ) -> impl Fn(f64) -> String {
        if self.base.fract() == 0.0 && specifier.precision.is_none() {
            specifier.trim = true;
        }
        let format = Format::new(specifier);
        let most = (self.base * count / self.tick_values(domain, 10).len() as f64).max(1.0);
        move |value| {
            let nearest_power = self.power(javascript::round(self.log(value, domain)), domain);
            let mut multiple = value / nearest_power;
            if multiple * self.base < self.base - 0.5 {
                multiple *= self.base;
            }
            if count.is_infinite() || multiple <= most {
                format.text(value)
            } else {
                String::new()
            }
        }
    }

    fn default_specifier(&self) -> Specifier {
        Specifier {
            comma: self.base != 10.0,
            notation: if self.base == 10.0 {
                Notation::Prefix
            } else {
                Notation::Shortest
            },
            ..Specifier::default()
        }
    }
}

impl Transform for Logarithm {
    fn transformed(&self, value: f64, domain: (f64, f64)) -> f64 {
        if domain.0 < 0.0 {
            -(-value).ln()
        } else {
            value.ln()
        }
    }

    fn untransformed(&self, transformed: f64, domain: (f64, f64)) -> f64 {
        if domain.0 < 0.0 {
            -(-transformed).exp()
        } else {
            transformed.exp()
        }
    }

    fn nice(&self, domain: (f64, f64), _count: usize) -> (f64, f64) {
        (
            self.power(self.log(domain.0, domain).floor(), domain),
            self.power(self.log(domain.1, domain).ceil(), domain),
        )
    }

    fn ticks(&self, domain: (f64, f64), count: usize) -> Vec<(f64, String)> {
        let label = self.tick_format(domain, count as f64, self.default_specifier());
        self.tick_values(domain, count)
            .into_iter()
            .map(|value| (value, label(value)))
            .collect()
    }
}

impl Log {
    /// Sets the base of the logarithm.
    ///
    /// Ticks sit on powers of the base, and [`nice`](Log::nice) widens the
    /// domain to them.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Log;
    ///
    /// let bytes = Log::new([1.0, 32.0], (0.0, 100.0)).base(2.0);
    /// let labels: Vec<String> = bytes.ticks(10).into_iter().map(|tick| tick.label).collect();
    /// assert_eq!(labels, ["1", "2", "4", "8", "16", "32"]);
    /// ```
    pub fn base(mut self, base: f64) -> Self {
        self.transform.base = base;
        self
    }

    /// Returns a function that labels this scale's ticks with `specifier`.
    ///
    /// The function returns an empty label for some ticks, so that about
    /// `count` labels remain. Those nearest a power of the base are kept. An
    /// infinite `count` keeps every label. A specifier without a precision
    /// drops trailing zeros when the base is a whole number.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::scale::Log;
    ///
    /// let x = Log::new([1.0, 100.0], (0.0, 300.0));
    /// let label = x.tick_format(5.0, "$,.0f".parse()?);
    /// assert_eq!(label(10.0), "$10");
    /// assert_eq!(label(20.0), "$20");
    /// assert_eq!(label(70.0), "");
    /// # Ok::<(), gpui_vis_layout::format::InvalidSpecifier>(())
    /// ```
    pub fn tick_format(&self, count: f64, specifier: Specifier) -> impl Fn(f64) -> String + use<> {
        self.transform.tick_format(self.domain(), count, specifier)
    }
}
