//! Many shapes as one path.

use kurbo::{BezPath, Shape};

/// How far a curve of the path may run from the shape's outline, in the shape's units.
const TOLERANCE: f64 = 0.1;

/// Returns one path that holds the outline of every shape.
///
/// A chart with thousands of dots or glyphs of one color paints several times
/// faster as one path than as a path each. Where two shapes overlap, a
/// translucent fill covers the overlap once, so it does not darken there.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::shape::merged;
/// use kurbo::{Rect, Shape};
///
/// let squares = [(0.0, 0.0), (10.0, 0.0)].map(|(x, y)| Rect::new(x, y, x + 4.0, y + 4.0));
/// let path = merged(squares);
/// assert_eq!(path.to_svg(), "M0,0 L4,0 L4,4 L0,4 Z M10,0 L14,0 L14,4 L10,4 Z");
/// assert_eq!(path.area(), 32.0);
/// ```
pub fn merged(shapes: impl IntoIterator<Item = impl Shape>) -> BezPath {
    let mut path = BezPath::new();
    for shape in shapes {
        path.extend(shape.path_elements(TOLERANCE));
    }
    path
}

#[cfg(test)]
mod tests {
    use kurbo::{Circle, Rect};

    use super::*;

    #[test]
    fn no_shapes_give_an_empty_path() {
        assert!(merged(Vec::<Rect>::new()).is_empty());
    }

    #[test]
    fn each_shape_is_a_subpath_of_its_own() {
        let centers = [(0.0, 0.0), (10.0, 5.0), (20.0, 10.0)];
        let dots = centers.map(|center| Circle::new(center, 2.0));
        let path = merged(dots);
        let starts = |path: &BezPath| path.to_svg().matches('M').count();
        assert_eq!(starts(&path), 3);
        assert_eq!(path.bounding_box(), Rect::new(-2.0, -2.0, 22.0, 12.0));
        let alone: f64 = dots.iter().map(|dot| dot.to_path(TOLERANCE).area()).sum();
        assert!((path.area() - alone).abs() < 1e-9);
    }
}
