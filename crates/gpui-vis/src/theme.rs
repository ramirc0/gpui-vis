//! Default colors and sizes.

use gpui::{Hsla, WindowAppearance, rgb};

/// The colors and sizes that axes, grids and labels use unless told otherwise.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Colors for series and categories, cycled in order.
    pub palette: Vec<Hsla>,
    /// The color of labels and titles.
    pub text: Hsla,
    /// The color of axis lines and tick marks.
    pub axis: Hsla,
    /// The color of grid lines.
    pub grid: Hsla,
    /// The background of tooltips.
    pub surface: Hsla,
    /// The color of the outline around tooltips.
    pub border: Hsla,
    /// The font size of labels, in pixels.
    pub font_size: f64,
}

impl Theme {
    /// Returns the theme for light backgrounds.
    pub fn light() -> Self {
        Self {
            palette: palette(),
            text: rgb(0x374151).into(),
            axis: rgb(0x9ca3af).into(),
            grid: rgb(0xe5e7eb).into(),
            surface: rgb(0xffffff).into(),
            border: rgb(0xd1d5db).into(),
            font_size: 12.0,
        }
    }

    /// Returns the theme for dark backgrounds.
    pub fn dark() -> Self {
        Self {
            palette: palette(),
            text: rgb(0xd1d5db).into(),
            axis: rgb(0x6b7280).into(),
            grid: rgb(0x374151).into(),
            surface: rgb(0x1f2937).into(),
            border: rgb(0x4b5563).into(),
            font_size: 12.0,
        }
    }

    pub(crate) fn matching(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

/// d3's `schemeObservable10`.
fn palette() -> Vec<Hsla> {
    [
        0x4269d0, 0xefb118, 0xff725c, 0x6cc5b0, 0x3ca951, 0xff8ab7, 0xa463f2, 0x97bbf5, 0x9c6b4e,
        0x9498a0,
    ]
    .into_iter()
    .map(|hex| rgb(hex).into())
    .collect()
}
