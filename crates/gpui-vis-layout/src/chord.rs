//! Chord diagrams: groups around a circle, joined by ribbons as wide as the
//! flows between them.
//!
//! After d3-chord's `chord.js` and `ribbon.js`.

use std::cmp::Ordering;
use std::f64::consts::{FRAC_PI_2, TAU};

use kurbo::{BezPath, Point, Vec2};

use crate::shape::{Sector, arc::arc};

/// The least pad angle that narrows a ribbon, as in d3-chord.
const EPSILON: f64 = 1e-12;

type Compare = fn(&f64, &f64) -> Ordering;

/// Lays out a square matrix of flows as a chord diagram.
///
/// `matrix[i][j]` is the flow from group `i` to group `j`. Each group gets an
/// arc of the circle in proportion to its row sum, and each pair of groups
/// with a flow gets a [`Ribbon`].
///
/// # Examples
///
/// ```
/// use std::f64::consts::PI;
///
/// use gpui_vis_layout::chord::Chord;
///
/// let trade = [[0.0, 3.0], [1.0, 0.0]];
/// let chords = Chord::new().chords(&trade);
/// assert_eq!(chords.groups[0].end_angle, 1.5 * PI);
/// assert_eq!(chords.ribbons.len(), 1);
/// assert_eq!(chords.ribbons[0].source.value, 3.0);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Chord {
    directed: bool,
    transposed: bool,
    pad_angle: f64,
    sort_groups: Option<Compare>,
    sort_subgroups: Option<Compare>,
    sort_chords: Option<Compare>,
}

/// The result of [`Chord::chords`].
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::chord::Chord;
///
/// let chords = Chord::new().chords(&[[1.0, 2.0], [3.0, 4.0]]);
/// assert_eq!((chords.groups.len(), chords.ribbons.len()), (2, 3));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chords {
    /// One arc per row of the matrix, in row order.
    pub groups: Vec<Group>,
    /// One ribbon per pair of groups with a flow between them.
    pub ribbons: Vec<Ribbon>,
}

/// An arc of the circle: a whole group, or the part of a group where one
/// ribbon ends.
///
/// Angles are in radians, clockwise from twelve o'clock.
///
/// # Examples
///
/// ```
/// use std::f64::consts::PI;
///
/// use gpui_vis_layout::chord::Chord;
///
/// let chords = Chord::new().chords(&[[1.0, 0.0], [0.0, 1.0]]);
/// let second = chords.groups[1];
/// assert_eq!((second.index, second.value), (1, 1.0));
/// assert_eq!((second.start_angle, second.end_angle), (PI, 2.0 * PI));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    /// The row of the matrix.
    pub index: usize,
    /// The flow the arc stands for.
    pub value: f64,
    /// Where the arc starts.
    pub start_angle: f64,
    /// Where the arc ends.
    pub end_angle: f64,
}

/// The band between two arcs. It shows the flows between two groups, or a
/// group's flow to itself.
///
/// In an undirected layout the source is the end with the larger flow. In a
/// [`directed`](Chord::directed) one the flow runs from source to target.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::chord::Chord;
///
/// let chords = Chord::new().chords(&[[0.0, 1.0], [5.0, 0.0]]);
/// let ribbon = chords.ribbons[0];
/// assert_eq!((ribbon.source.index, ribbon.source.value), (1, 5.0));
/// assert_eq!((ribbon.target.index, ribbon.target.value), (0, 1.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ribbon {
    /// The arc at one end.
    pub source: Group,
    /// The arc at the other end.
    pub target: Group,
}

impl Chord {
    /// Creates an undirected layout without padding. Groups, the ribbon
    /// ends inside a group and the ribbons keep the order of the matrix.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::f64::consts::TAU;
    ///
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().chords(&[[1.0, 1.0], [1.0, 1.0]]);
    /// assert_eq!(chords.groups[1].end_angle, TAU);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives each group an arc for what it sends and what it receives. Each
    /// nonzero cell then gets a ribbon of its own, from its row to its column.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().directed().chords(&[[0.0, 1.0], [5.0, 0.0]]);
    /// assert_eq!(chords.groups[0].value, 6.0);
    /// assert_eq!(chords.ribbons.len(), 2);
    /// ```
    pub fn directed(mut self) -> Self {
        self.directed = true;
        self
    }

    /// Reads `matrix[i][j]` as the flow from `j` to `i`.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().transposed().chords(&[[0.0, 1.0], [5.0, 0.0]]);
    /// assert_eq!(chords.groups[0].value, 5.0);
    /// ```
    pub fn transposed(mut self) -> Self {
        self.transposed = true;
        self
    }

    /// Sets the gap between two groups, in radians.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().pad_angle(0.1).chords(&[[1.0, 0.0], [0.0, 1.0]]);
    /// let gap = chords.groups[1].start_angle - chords.groups[0].end_angle;
    /// assert!((gap - 0.1).abs() < 1e-12);
    /// ```
    pub fn pad_angle(mut self, angle: f64) -> Self {
        self.pad_angle = angle.max(0.0);
        self
    }

    /// Orders the groups around the circle by comparing their values.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().sort_groups(|a, b| b.total_cmp(a)).chords(&[[1.0, 0.0], [0.0, 3.0]]);
    /// assert_eq!(chords.groups[1].start_angle, 0.0);
    /// ```
    pub fn sort_groups(mut self, compare: fn(&f64, &f64) -> Ordering) -> Self {
        self.sort_groups = Some(compare);
        self
    }

    /// Orders the ribbon ends inside each group by comparing their values.
    /// In a directed layout an incoming end has a negative value.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().sort_subgroups(f64::total_cmp).chords(&[[0.0, 5.0, 1.0], [0.0; 3], [0.0; 3]]);
    /// let small = chords.ribbons[1].source;
    /// assert_eq!((small.value, small.start_angle), (1.0, 0.0));
    /// ```
    pub fn sort_subgroups(mut self, compare: fn(&f64, &f64) -> Ordering) -> Self {
        self.sort_subgroups = Some(compare);
        self
    }

    /// Orders the ribbons by comparing the sums of their two values. The
    /// order decides which ribbon is drawn on top.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().sort_chords(f64::total_cmp).chords(&[[9.0, 1.0], [1.0, 9.0]]);
    /// assert_eq!(chords.ribbons[0].source.value, 1.0);
    /// ```
    pub fn sort_chords(mut self, compare: fn(&f64, &f64) -> Ordering) -> Self {
        self.sort_chords = Some(compare);
        self
    }

    /// Returns the groups and ribbons of `matrix`.
    ///
    /// # Panics
    ///
    /// Panics when a row is shorter than the matrix is tall.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let matrix = vec![vec![0.0, 2.0, 1.0], vec![2.0, 0.0, 0.0], vec![1.0, 0.0, 0.0]];
    /// let chords = Chord::new().chords(&matrix);
    /// let values: Vec<f64> = chords.groups.iter().map(|group| group.value).collect();
    /// assert_eq!(values, [3.0, 2.0, 1.0]);
    /// ```
    pub fn chords(&self, matrix: &[impl AsRef<[f64]>]) -> Chords {
        let count = matrix.len();
        let cell = |row: usize, column: usize| {
            if self.transposed {
                matrix[column].as_ref()[row]
            } else {
                matrix[row].as_ref()[column]
            }
        };
        let is_flow = |value: f64| value != 0.0 && !value.is_nan();

        let sums: Vec<f64> = (0..count)
            .map(|row| {
                let mut sum = 0.0;
                for column in 0..count {
                    sum += cell(row, column);
                    if self.directed {
                        sum += cell(column, row);
                    }
                }
                sum
            })
            .collect();
        let total: f64 = sums.iter().sum();
        let per_value = (TAU - self.pad_angle * count as f64).max(0.0) / total;
        let gap = if is_flow(per_value) {
            self.pad_angle
        } else {
            TAU / count as f64
        };

        let mut order: Vec<usize> = (0..count).collect();
        if let Some(compare) = self.sort_groups {
            order.sort_by(|&a, &b| compare(&sums[a], &sums[b]));
        }

        let mut groups = vec![None; count];
        let mut ends: Vec<(Option<Group>, Option<Group>)> = vec![(None, None); count * count];
        let mut angle = 0.0;
        for row in order {
            let start = angle;
            let mut end = |value: f64| {
                let start_angle = angle;
                angle += value * per_value;
                Some(Group {
                    index: row,
                    value,
                    start_angle,
                    end_angle: angle,
                })
            };
            if self.directed {
                // A flow into the row has a negative value here, as in d3.
                let incoming = (0..count).rev().map(|from| (from, -cell(from, row)));
                let outgoing = (0..count).map(|to| (to, cell(row, to)));
                let mut flows: Vec<(usize, f64)> = incoming
                    .chain(outgoing)
                    .filter(|flow| is_flow(flow.1))
                    .collect();
                if let Some(compare) = self.sort_subgroups {
                    flows.sort_by(|a, b| compare(&a.1, &b.1));
                }
                for (other, signed) in flows {
                    if signed.is_sign_negative() {
                        ends[other * count + row].1 = end(-signed);
                    } else {
                        ends[row * count + other].0 = end(signed);
                    }
                }
            } else {
                let mut others: Vec<usize> = (0..count)
                    .filter(|&other| is_flow(cell(row, other)) || is_flow(cell(other, row)))
                    .collect();
                if let Some(compare) = self.sort_subgroups {
                    others.sort_by(|&a, &b| compare(&cell(row, a), &cell(row, b)));
                }
                for other in others {
                    let pair = if row < other {
                        let pair = &mut ends[row * count + other];
                        pair.0 = end(cell(row, other));
                        pair
                    } else {
                        let pair = &mut ends[other * count + row];
                        pair.1 = end(cell(row, other));
                        if row == other {
                            pair.0 = pair.1;
                        }
                        pair
                    };
                    if let (Some(source), Some(target)) = *pair
                        && source.value < target.value
                    {
                        *pair = (Some(target), Some(source));
                    }
                }
            }
            groups[row] = Some(Group {
                index: row,
                value: sums[row],
                start_angle: start,
                end_angle: angle,
            });
            angle += gap;
        }

        let mut ribbons: Vec<Ribbon> = ends
            .into_iter()
            .filter_map(|(source, target)| {
                Some(Ribbon {
                    source: source?,
                    target: target?,
                })
            })
            .collect();
        if let Some(compare) = self.sort_chords {
            let sum = |ribbon: &Ribbon| ribbon.source.value + ribbon.target.value;
            ribbons.sort_by(|a, b| compare(&sum(a), &sum(b)));
        }
        Chords {
            groups: groups.into_iter().flatten().collect(),
            ribbons,
        }
    }
}

impl Group {
    /// Returns the arc's shape between two radii.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let chords = Chord::new().pad_angle(0.05).chords(&[[1.0, 2.0], [3.0, 4.0]]);
    /// let ring: Vec<_> = chords.groups.iter().map(|group| group.sector(90.0, 100.0).path()).collect();
    /// assert_eq!(ring.len(), 2);
    /// ```
    pub fn sector(&self, inner_radius: f64, outer_radius: f64) -> Sector {
        Sector::new(inner_radius, outer_radius, self.start_angle, self.end_angle)
    }

    /// Returns the arc with `by` taken from each side. An arc too short for
    /// that shrinks to its middle.
    fn narrowed(mut self, by: f64) -> Self {
        if (self.end_angle - self.start_angle).abs() > by * 2.0 + EPSILON {
            let inward = by.copysign(self.end_angle - self.start_angle);
            self.start_angle += inward;
            self.end_angle -= inward;
        } else {
            self.start_angle = f64::midpoint(self.start_angle, self.end_angle);
            self.end_angle = self.start_angle;
        }
        self
    }

    /// Returns the angles as d3-path counts them, from three o'clock.
    fn span(&self) -> (f64, f64) {
        (self.start_angle - FRAC_PI_2, self.end_angle - FRAC_PI_2)
    }
}

impl Ribbon {
    /// Returns the ribbon with both ends narrowed by `pad_angle` in total,
    /// which leaves a gap between neighbors.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    ///
    /// let ribbon = Chord::new().chords(&[[0.0, 1.0], [1.0, 0.0]]).ribbons[0];
    /// let padded = ribbon.padded(0.2);
    /// assert_eq!(padded.source.start_angle, ribbon.source.start_angle + 0.1);
    /// assert_eq!(padded.source.end_angle, ribbon.source.end_angle - 0.1);
    /// ```
    pub fn padded(mut self, pad_angle: f64) -> Self {
        let half = pad_angle / 2.0;
        if half > EPSILON {
            self.source = self.source.narrowed(half);
            self.target = self.target.narrowed(half);
        }
        self
    }

    /// Returns the ribbon's outline about the origin: an arc at each end,
    /// joined by curves that bend toward the center.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    /// use gpui_vis_layout::kurbo::Shape;
    ///
    /// let ribbon = Chord::new().chords(&[[0.0, 1.0], [1.0, 0.0]]).ribbons[0];
    /// let bounds = ribbon.path(100.0).bounding_box();
    /// assert!((bounds.width() - 200.0).abs() < 1e-3);
    /// ```
    pub fn path(&self, radius: f64) -> BezPath {
        self.outline(radius, None)
    }

    /// Returns the outline of a ribbon that ends in an arrowhead at its
    /// target. The head starts `head_radius` inside `radius`. d3 uses 10.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::chord::Chord;
    /// use gpui_vis_layout::kurbo::PathEl;
    ///
    /// let ribbon = Chord::new().directed().chords(&[[0.0, 1.0], [0.0, 0.0]]).ribbons[0];
    /// let arrow = ribbon.arrow(100.0, 10.0);
    /// let lines = arrow.elements().iter().filter(|element| matches!(element, PathEl::LineTo(_)));
    /// assert_eq!(lines.count(), 2);
    /// ```
    pub fn arrow(&self, radius: f64, head_radius: f64) -> BezPath {
        self.outline(radius, Some(head_radius))
    }

    fn outline(&self, radius: f64, head_radius: Option<f64>) -> BezPath {
        let (source, target) = (self.source.span(), self.target.span());
        let on_circle = |radius: f64, angle: f64| (radius * Vec2::from_angle(angle)).to_point();
        let start = on_circle(radius, source.0);
        let mut path = BezPath::new();
        path.move_to(start);
        arc(&mut path, Point::ORIGIN, radius, source.0, source.1, false);
        if source != target {
            match head_radius {
                Some(head_radius) => {
                    let neck = radius - head_radius;
                    path.quad_to(Point::ORIGIN, on_circle(neck, target.0));
                    path.line_to(on_circle(radius, f64::midpoint(target.0, target.1)));
                    path.line_to(on_circle(neck, target.1));
                }
                None => {
                    path.quad_to(Point::ORIGIN, on_circle(radius, target.0));
                    arc(&mut path, Point::ORIGIN, radius, target.0, target.1, false);
                }
            }
        }
        path.quad_to(Point::ORIGIN, start);
        path.close_path();
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_matrix_has_no_groups() {
        assert_eq!(Chord::new().chords(&[[0.0; 0]; 0]), Chords::default());
    }

    #[test]
    fn a_wide_pad_shrinks_a_short_end_to_its_middle() {
        let ribbon = Chord::new().chords(&[[0.0, 1.0], [1.0, 0.0]]).ribbons[0];
        let padded = ribbon.padded(10.0);
        assert_eq!(padded.source.start_angle, padded.source.end_angle);
        assert_eq!(padded.source.start_angle, std::f64::consts::FRAC_PI_2);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn a_short_row_panics() {
        let _ = Chord::new().chords(&[vec![1.0, 2.0], vec![3.0]]);
    }
}
