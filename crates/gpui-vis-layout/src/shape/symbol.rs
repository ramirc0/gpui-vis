//! After d3-shape's `symbol.js` and `symbol/*.js`.

use std::f64::consts::{PI, TAU};

use kurbo::{BezPath, Point, Vec2};

use super::arc::arc;

/// A small shape that marks a point, as in a scatter plot or a legend.
///
/// The first seven are made to be filled. `Plus`, `Times`, `Triangle2`,
/// `Asterisk`, `Square2` and `Diamond2` are made to be stroked, with a line
/// about 1.5 px wide.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::Symbol;
///
/// let star = Symbol::Star.path((10.0, 20.0), 64.0);
/// assert!((kurbo::Shape::area(&star).abs() - 64.0).abs() < 1e-9);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Symbol {
    /// A circle.
    Circle,
    /// A Greek cross, with arms as long as they are wide.
    Cross,
    /// A rhombus, taller than it is wide.
    Diamond,
    /// A square.
    Square,
    /// A five-pointed star.
    Star,
    /// A triangle that points up.
    Triangle,
    /// A Y shape.
    Wye,
    /// Two crossing lines, upright.
    Plus,
    /// Two crossing lines, diagonal.
    Times,
    /// A triangle that points up, sized to be stroked.
    Triangle2,
    /// Three crossing lines.
    Asterisk,
    /// A square, sized to be stroked.
    Square2,
    /// A square that stands on a corner, sized to be stroked.
    Diamond2,
}

impl Symbol {
    /// The symbols made to be filled.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Symbol;
    ///
    /// let series = 9;
    /// let symbol = Symbol::FILLED[series % Symbol::FILLED.len()];
    /// assert_eq!(symbol, Symbol::Diamond);
    /// ```
    pub const FILLED: [Symbol; 7] = [
        Symbol::Circle,
        Symbol::Cross,
        Symbol::Diamond,
        Symbol::Square,
        Symbol::Star,
        Symbol::Triangle,
        Symbol::Wye,
    ];

    /// The symbols made to be stroked.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Symbol;
    ///
    /// assert_eq!(Symbol::STROKED[1], Symbol::Plus);
    /// ```
    pub const STROKED: [Symbol; 7] = [
        Symbol::Circle,
        Symbol::Plus,
        Symbol::Times,
        Symbol::Triangle2,
        Symbol::Asterisk,
        Symbol::Square2,
        Symbol::Diamond2,
    ];

    /// Returns the symbol's path around `center`.
    ///
    /// `area` is in square pixels. A symbol made to be filled covers that
    /// area. One made to be stroked is sized to look as heavy as a filled
    /// one of that area.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::shape::Symbol;
    ///
    /// let square = Symbol::Square.path((10.0, 10.0), 16.0);
    /// assert_eq!(square.to_svg(), "M8,8 L12,8 L12,12 L8,12 Z");
    /// ```
    pub fn path(self, center: impl Into<Point>, area: f64) -> BezPath {
        let center = center.into();
        let mut path = BezPath::new();
        let mut outline = |corners: &[(f64, f64)]| {
            for (index, &corner) in corners.iter().enumerate() {
                if index == 0 {
                    path.move_to(center + corner);
                } else {
                    path.line_to(center + corner);
                }
            }
            path.close_path();
        };
        let sqrt3 = 3f64.sqrt();
        match self {
            Symbol::Circle => {
                let r = (area / PI).sqrt();
                path.move_to(center + (r, 0.0));
                arc(&mut path, center, r, 0.0, TAU, false);
            }
            Symbol::Cross => {
                let r = (area / 5.0).sqrt() / 2.0;
                let r3 = 3.0 * r;
                outline(&[
                    (-r3, -r),
                    (-r, -r),
                    (-r, -r3),
                    (r, -r3),
                    (r, -r),
                    (r3, -r),
                    (r3, r),
                    (r, r),
                    (r, r3),
                    (-r, r3),
                    (-r, r),
                    (-r3, r),
                ]);
            }
            Symbol::Diamond => {
                let tan30 = (1f64 / 3.0).sqrt();
                let y = (area / (tan30 * 2.0)).sqrt();
                let x = y * tan30;
                outline(&[(0.0, -y), (x, 0.0), (0.0, y), (-x, 0.0)]);
            }
            Symbol::Diamond2 => {
                let r = area.sqrt() * 0.62625;
                outline(&[(0.0, -r), (r, 0.0), (0.0, r), (-r, 0.0)]);
            }
            Symbol::Square => {
                let half = area.sqrt() / 2.0;
                outline(&[(-half, -half), (half, -half), (half, half), (-half, half)]);
            }
            Symbol::Square2 => {
                let r = area.sqrt() * 0.4431;
                outline(&[(r, r), (r, -r), (-r, -r), (-r, r)]);
            }
            Symbol::Star => {
                let inner = (PI / 10.0).sin() / (7.0 * PI / 10.0).sin();
                let r = (area * 0.890_813_091_529_285_2).sqrt();
                let dent = Vec2::new((TAU / 10.0).sin(), -(TAU / 10.0).cos()) * inner * r;
                let mut corners = Vec::with_capacity(10);
                for point in 0..5 {
                    let (s, c) = (TAU * f64::from(point) / 5.0).sin_cos();
                    corners.push((s * r, -c * r));
                    corners.push((c * dent.x - s * dent.y, s * dent.x + c * dent.y));
                }
                outline(&corners);
            }
            Symbol::Triangle => {
                let y = -(area / (sqrt3 * 3.0)).sqrt();
                outline(&[(0.0, y * 2.0), (-sqrt3 * y, -y), (sqrt3 * y, -y)]);
            }
            Symbol::Triangle2 => {
                let s = area.sqrt() * 0.6824;
                let (t, u) = (s / 2.0, s * sqrt3 / 2.0);
                outline(&[(0.0, -s), (u, t), (-u, t)]);
            }
            Symbol::Wye => {
                let (c, s) = (-0.5, sqrt3 / 2.0);
                let k = 1.0 / 12f64.sqrt();
                let r = (area / ((k / 2.0 + 1.0) * 3.0)).sqrt();
                let (x0, y0) = (r / 2.0, r * k);
                let (x1, y1) = (x0, r * k + r);
                let (x2, y2) = (-x1, y1);
                outline(&[
                    (x0, y0),
                    (x1, y1),
                    (x2, y2),
                    (c * x0 - s * y0, s * x0 + c * y0),
                    (c * x1 - s * y1, s * x1 + c * y1),
                    (c * x2 - s * y2, s * x2 + c * y2),
                    (c * x0 + s * y0, c * y0 - s * x0),
                    (c * x1 + s * y1, c * y1 - s * x1),
                    (c * x2 + s * y2, c * y2 - s * x2),
                ]);
            }
            Symbol::Plus => {
                let r = (area - (area / 7.0).min(2.0)).sqrt() * 0.87559;
                strokes(
                    &mut path,
                    center,
                    &[[(-r, 0.0), (r, 0.0)], [(0.0, r), (0.0, -r)]],
                );
            }
            Symbol::Times => {
                let r = (area - (area / 6.0).min(1.7)).sqrt() * 0.6189;
                strokes(&mut path, center, &[[(-r, -r), (r, r)], [(-r, r), (r, -r)]]);
            }
            Symbol::Asterisk => {
                let r = (area + (area / 28.0).min(0.75)).sqrt() * 0.59436;
                let (t, u) = (r / 2.0, r / 2.0 * sqrt3);
                let lines = [
                    [(0.0, r), (0.0, -r)],
                    [(-u, -t), (u, t)],
                    [(-u, t), (u, -t)],
                ];
                strokes(&mut path, center, &lines);
            }
        }
        path
    }
}

/// Appends one open line per pair of offsets from `center`.
fn strokes(path: &mut BezPath, center: Point, lines: &[[(f64, f64); 2]]) {
    for &[from, to] in lines {
        path.move_to(center + from);
        path.line_to(center + to);
    }
}
