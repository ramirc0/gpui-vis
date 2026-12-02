//! Colors for categories and color ramps for numbers.
//!
//! A ramp is a function from a number between 0 and 1 to a color. A number
//! outside that span gets the color of the nearer end. Hand a ramp to
//! [`Sequential`](crate::scale::Sequential) or
//! [`Diverging`](crate::scale::Diverging) to color data by value.
//!
//! The colors are from d3-scale-chromatic. `viridis`, `magma`, `inferno` and
//! `plasma` are sampled at 16 stops. The others take the largest ColorBrewer
//! scheme. A ramp runs straight from one stop to the next in sRGB, where d3
//! steps through 256 colors or fits a spline.

use gpui::{Hsla, Rgba, rgb};

/// Returns ten colors for series and categories: d3's `schemeObservable10`.
/// It is the default of [`Theme::palette`](crate::Theme::palette).
///
/// # Examples
///
/// ```
/// use gpui_vis::{palette, scale::Ordinal};
///
/// let color = Ordinal::new(["Chrome", "Firefox"], palette::observable10());
/// assert_eq!(color[&"Chrome"], gpui::rgb(0x4269d0).into());
/// ```
pub fn observable10() -> Vec<Hsla> {
    [
        0x4269d0, 0xefb118, 0xff725c, 0x6cc5b0, 0x3ca951, 0xff8ab7, 0xa463f2, 0x97bbf5, 0x9c6b4e,
        0x9498a0,
    ]
    .into_iter()
    .map(|hex| rgb(hex).into())
    .collect()
}

/// Returns the color at `t` along evenly spaced `stops`.
fn ramp(stops: &[u32], t: f64) -> Hsla {
    let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
    let position = t * (stops.len() - 1) as f64;
    let below = (position as usize).min(stops.len() - 2);
    let (from, to) = (rgb(stops[below]), rgb(stops[below + 1]));
    let along = (position - below as f64) as f32;
    let mix = |from: f32, to: f32| from + (to - from) * along;
    Rgba {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: 1.0,
    }
    .into()
}

/// Dark purple through green to yellow. It reads evenly, also in gray and for color-blind readers.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::viridis;
///
/// assert_eq!(viridis(0.0), Hsla::from(rgb(0x440154)));
/// assert_eq!(viridis(1.0), Hsla::from(rgb(0xfde725)));
/// ```
pub fn viridis(t: f64) -> Hsla {
    const STOPS: [u32; 16] = [
        0x440154, 0x481a6c, 0x472f7d, 0x414487, 0x39568c, 0x31688e, 0x2a788e, 0x23888e, 0x1f988b,
        0x22a884, 0x35b779, 0x54c568, 0x7ad151, 0xa5db36, 0xd2e21b, 0xfde725,
    ];
    ramp(&STOPS, t)
}

/// Black through purple and orange to pale yellow.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::magma;
///
/// assert_eq!(magma(0.0), Hsla::from(rgb(0x000004)));
/// assert_eq!(magma(1.0), Hsla::from(rgb(0xfcfdbf)));
/// ```
pub fn magma(t: f64) -> Hsla {
    const STOPS: [u32; 16] = [
        0x000004, 0x0b0924, 0x20114b, 0x3b0f70, 0x57157e, 0x721f81, 0x8c2981, 0xa8327d, 0xc43c75,
        0xde4968, 0xf1605d, 0xfa7f5e, 0xfe9f6d, 0xfebf84, 0xfddea0, 0xfcfdbf,
    ];
    ramp(&STOPS, t)
}

/// Black through red and orange to pale yellow.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::inferno;
///
/// assert_eq!(inferno(0.0), Hsla::from(rgb(0x000004)));
/// assert_eq!(inferno(1.0), Hsla::from(rgb(0xfcffa4)));
/// ```
pub fn inferno(t: f64) -> Hsla {
    const STOPS: [u32; 16] = [
        0x000004, 0x0c0826, 0x240c4f, 0x420a68, 0x5d126e, 0x781c6d, 0x932667, 0xae305c, 0xc73e4c,
        0xdd513a, 0xed6925, 0xf8850f, 0xfca50a, 0xfac62d, 0xf2e661, 0xfcffa4,
    ];
    ramp(&STOPS, t)
}

/// Dark blue through magenta to yellow.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::plasma;
///
/// assert_eq!(plasma(0.0), Hsla::from(rgb(0x0d0887)));
/// assert_eq!(plasma(1.0), Hsla::from(rgb(0xf0f921)));
/// ```
pub fn plasma(t: f64) -> Hsla {
    const STOPS: [u32; 16] = [
        0x0d0887, 0x330597, 0x5002a2, 0x6a00a8, 0x8405a7, 0x9c179e, 0xb12a90, 0xc33d80, 0xd35171,
        0xe16462, 0xed7953, 0xf68f44, 0xfca636, 0xfec029, 0xf9dc24, 0xf0f921,
    ];
    ramp(&STOPS, t)
}

/// Near white to dark blue.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::blues;
///
/// assert_eq!(blues(0.0), Hsla::from(rgb(0xf7fbff)));
/// assert_eq!(blues(1.0), Hsla::from(rgb(0x08306b)));
/// ```
pub fn blues(t: f64) -> Hsla {
    const STOPS: [u32; 9] = [
        0xf7fbff, 0xdeebf7, 0xc6dbef, 0x9ecae1, 0x6baed6, 0x4292c6, 0x2171b5, 0x08519c, 0x08306b,
    ];
    ramp(&STOPS, t)
}

/// Near white to dark green.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::greens;
///
/// assert_eq!(greens(0.0), Hsla::from(rgb(0xf7fcf5)));
/// assert_eq!(greens(1.0), Hsla::from(rgb(0x00441b)));
/// ```
pub fn greens(t: f64) -> Hsla {
    const STOPS: [u32; 9] = [
        0xf7fcf5, 0xe5f5e0, 0xc7e9c0, 0xa1d99b, 0x74c476, 0x41ab5d, 0x238b45, 0x006d2c, 0x00441b,
    ];
    ramp(&STOPS, t)
}

/// White to black.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::greys;
///
/// assert_eq!(greys(0.0), Hsla::from(rgb(0xffffff)));
/// assert_eq!(greys(1.0), Hsla::from(rgb(0x000000)));
/// ```
pub fn greys(t: f64) -> Hsla {
    const STOPS: [u32; 9] = [
        0xffffff, 0xf0f0f0, 0xd9d9d9, 0xbdbdbd, 0x969696, 0x737373, 0x525252, 0x252525, 0x000000,
    ];
    ramp(&STOPS, t)
}

/// Near white to dark orange.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::oranges;
///
/// assert_eq!(oranges(0.0), Hsla::from(rgb(0xfff5eb)));
/// assert_eq!(oranges(1.0), Hsla::from(rgb(0x7f2704)));
/// ```
pub fn oranges(t: f64) -> Hsla {
    const STOPS: [u32; 9] = [
        0xfff5eb, 0xfee6ce, 0xfdd0a2, 0xfdae6b, 0xfd8d3c, 0xf16913, 0xd94801, 0xa63603, 0x7f2704,
    ];
    ramp(&STOPS, t)
}

/// Near white to dark purple.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::purples;
///
/// assert_eq!(purples(0.0), Hsla::from(rgb(0xfcfbfd)));
/// assert_eq!(purples(1.0), Hsla::from(rgb(0x3f007d)));
/// ```
pub fn purples(t: f64) -> Hsla {
    const STOPS: [u32; 9] = [
        0xfcfbfd, 0xefedf5, 0xdadaeb, 0xbcbddc, 0x9e9ac8, 0x807dba, 0x6a51a3, 0x54278f, 0x3f007d,
    ];
    ramp(&STOPS, t)
}

/// Near white to dark red.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::reds;
///
/// assert_eq!(reds(0.0), Hsla::from(rgb(0xfff5f0)));
/// assert_eq!(reds(1.0), Hsla::from(rgb(0x67000d)));
/// ```
pub fn reds(t: f64) -> Hsla {
    const STOPS: [u32; 9] = [
        0xfff5f0, 0xfee0d2, 0xfcbba1, 0xfc9272, 0xfb6a4a, 0xef3b2c, 0xcb181d, 0xa50f15, 0x67000d,
    ];
    ramp(&STOPS, t)
}

/// Dark red through near white to dark blue, for a [`Diverging`](crate::scale::Diverging) scale.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::red_blue;
///
/// assert_eq!(red_blue(0.0), Hsla::from(rgb(0x67001f)));
/// assert_eq!(red_blue(1.0), Hsla::from(rgb(0x053061)));
/// ```
pub fn red_blue(t: f64) -> Hsla {
    const STOPS: [u32; 11] = [
        0x67001f, 0xb2182b, 0xd6604d, 0xf4a582, 0xfddbc7, 0xf7f7f7, 0xd1e5f0, 0x92c5de, 0x4393c3,
        0x2166ac, 0x053061,
    ];
    ramp(&STOPS, t)
}

/// Dark brown through near white to dark teal, for a [`Diverging`](crate::scale::Diverging) scale.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::brown_teal;
///
/// assert_eq!(brown_teal(0.0), Hsla::from(rgb(0x543005)));
/// assert_eq!(brown_teal(1.0), Hsla::from(rgb(0x003c30)));
/// ```
pub fn brown_teal(t: f64) -> Hsla {
    const STOPS: [u32; 11] = [
        0x543005, 0x8c510a, 0xbf812d, 0xdfc27d, 0xf6e8c3, 0xf5f5f5, 0xc7eae5, 0x80cdc1, 0x35978f,
        0x01665e, 0x003c30,
    ];
    ramp(&STOPS, t)
}

/// Dark red through yellow to dark blue, for a [`Diverging`](crate::scale::Diverging) scale.
///
/// Run backward, as `spectral(1.0 - t)`, it is the ramp of a scatter plot
/// colored by density: blue where points are few and red where they crowd.
///
/// # Examples
///
/// ```
/// use gpui::{Hsla, rgb};
/// use gpui_vis::palette::spectral;
///
/// assert_eq!(spectral(0.0), Hsla::from(rgb(0x9e0142)));
/// assert_eq!(spectral(0.5), Hsla::from(rgb(0xffffbf)));
/// assert_eq!(spectral(1.0), Hsla::from(rgb(0x5e4fa2)));
/// ```
pub fn spectral(t: f64) -> Hsla {
    const STOPS: [u32; 11] = [
        0x9e0142, 0xd53e4f, 0xf46d43, 0xfdae61, 0xfee08b, 0xffffbf, 0xe6f598, 0xabdda4, 0x66c2a5,
        0x3288bd, 0x5e4fa2,
    ];
    ramp(&STOPS, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ramp_runs_straight_between_two_stops() {
        let middle = Rgba::from(ramp(&[0x000000, 0x204060, 0xffffff], 0.25));
        let expected = Rgba::from(Hsla::from(rgb(0x102030)));
        for (actual, expected) in [
            (middle.r, expected.r),
            (middle.g, expected.g),
            (middle.b, expected.b),
        ] {
            assert!((actual - expected).abs() < 1e-5);
        }
    }

    #[test]
    fn a_ramp_holds_its_end_colors_outside_the_unit_span() {
        assert_eq!(viridis(-3.0), viridis(0.0));
        assert_eq!(viridis(7.0), viridis(1.0));
        assert_eq!(viridis(f64::NAN), viridis(0.0));
    }

    #[test]
    fn a_ramp_reaches_every_stop() {
        assert_eq!(greys(0.5), Hsla::from(rgb(0x969696)));
        assert_eq!(red_blue(0.5), Hsla::from(rgb(0xf7f7f7)));
    }
}
