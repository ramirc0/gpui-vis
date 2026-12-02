//! Shapes counted cell by cell, for charts with more marks than pixels.
//!
//! A scatter plot of a million dots costs the same to paint as an image of
//! the plot. [`Coverage`] counts how many dots lie over each pixel, and the
//! caller colors the cells and paints them as one image.

use std::{num::NonZero, thread};

use kurbo::Point;

/// How many times a side of a cell is sampled to find the share a disc covers.
const SAMPLES: usize = 4;
/// The fewest discs that are worth more than one thread.
const DISCS_PER_THREAD: usize = 50_000;
const MOST_THREADS: usize = 8;

/// A grid of cells, each holding how many discs lie over it.
///
/// The cell in column `c` and row `r` spans `c` to `c + 1` in x and `r` to
/// `r + 1` in y. A disc that covers part of a cell adds that share of 1.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::raster::Coverage;
///
/// let mut coverage = Coverage::new(4, 3);
/// coverage.add_discs([(1.5, 1.5), (1.5, 1.5), (3.5, 0.5)], 1.0);
/// assert_eq!(coverage.cells()[4 + 1], 2.0);
/// assert_eq!(coverage.cells()[3], 1.0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Coverage {
    columns: usize,
    rows: usize,
    cells: Vec<f32>,
    /// The top left cell of each stamp, by band of rows, while discs are added. Kept for its memory.
    corners: Vec<Vec<(i32, i32)>>,
}

impl Coverage {
    /// Returns an empty grid of `columns` by `rows` cells.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Coverage;
    ///
    /// let coverage = Coverage::new(800, 600);
    /// assert_eq!(coverage.cells().len(), 480_000);
    /// assert!(coverage.cells().iter().all(|cell| *cell == 0.0));
    /// ```
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            columns,
            rows,
            cells: vec![0.0; columns * rows],
            corners: Vec::new(),
        }
    }

    /// Empties the grid and gives it `columns` by `rows` cells.
    ///
    /// The grid keeps its memory. Fresh memory for a grid as large as a
    /// window costs more than the discs of a small chart, so a caller that
    /// makes one grid after another gains from using one grid again.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Coverage;
    ///
    /// let mut coverage = Coverage::new(4, 4);
    /// coverage.add_discs([(1.5, 1.5)], 1.0);
    /// coverage.reset(3, 2);
    /// assert_eq!(coverage, Coverage::new(3, 2));
    /// ```
    pub fn reset(&mut self, columns: usize, rows: usize) {
        (self.columns, self.rows) = (columns, rows);
        self.cells.clear();
        self.cells.resize(columns * rows, 0.0);
    }

    /// Returns the number of columns.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Coverage;
    ///
    /// assert_eq!(Coverage::new(800, 600).columns(), 800);
    /// ```
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the number of rows.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Coverage;
    ///
    /// assert_eq!(Coverage::new(800, 600).rows(), 600);
    /// ```
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Returns the cells row by row, the top row first.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Coverage;
    ///
    /// let mut coverage = Coverage::new(3, 2);
    /// coverage.add_discs([(2.5, 1.5)], 1.0);
    /// assert_eq!(coverage.cells().len(), 6);
    /// assert_eq!(coverage.cells()[3 + 2], 1.0);
    /// assert_eq!(coverage.cells()[0], 0.0);
    /// ```
    pub fn cells(&self) -> &[f32] {
        &self.cells
    }

    /// Adds a disc of `radius` cells about each center.
    ///
    /// A center moves to the middle of its cell first, so every disc has the
    /// same outline and the cost per disc is a few additions. Cells at the rim
    /// get the share of them that the disc covers. A center that is not
    /// finite is skipped, and so is the part of a disc outside the grid. A
    /// radius that is not above zero adds nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Coverage;
    ///
    /// let mut coverage = Coverage::new(5, 5);
    /// coverage.add_discs([(2.2, 2.9)], 1.5);
    /// let row = |row: usize| &coverage.cells()[5 * row..5 * (row + 1)];
    /// assert_eq!(row(2), [0.0, 1.0, 1.0, 1.0, 0.0]);
    /// assert!(row(1)[1] > 0.0 && row(1)[1] < 1.0);
    /// assert_eq!(row(0), [0.0; 5]);
    /// ```
    pub fn add_discs(&mut self, centers: impl IntoIterator<Item = impl Into<Point>>, radius: f64) {
        if !(radius > 0.0 && radius.is_finite()) || self.cells.is_empty() {
            return;
        }
        let reach = radius.ceil() as isize;
        let stamp = Stamp {
            side: (2 * reach + 1) as usize,
            shares: shares(radius, reach),
        };
        let (columns, rows) = (self.columns as isize, self.rows as isize);

        // Bands of rows share no cell, so each can have a thread of its own.
        let threads = thread::available_parallelism().map_or(1, NonZero::get);
        let most_bands = threads.min(MOST_THREADS).min(self.rows);
        // A power of two, so that the band of a row is a shift. A division per disc costs more.
        let rows_per_band = self.rows.div_ceil(most_bands).next_power_of_two();
        let shift = rows_per_band.trailing_zeros();
        let mut corners = std::mem::take(&mut self.corners);
        corners.resize_with(self.rows.div_ceil(rows_per_band), Vec::new);
        let mut discs = 0;
        // Moved by the reach, a center that can touch the grid is not negative,
        // so cutting off its fraction is the floor. `f64::floor` is a call on x86-64.
        let (moved, span) = (reach as f64, (2 * reach) as f64);
        for center in centers {
            let center = center.into();
            let (x, y) = (center.x + moved, center.y + moved);
            let touches =
                x >= 0.0 && x < columns as f64 + span && y >= 0.0 && y < rows as f64 + span;
            if !touches {
                continue;
            }
            let (left, top) = (x as isize - 2 * reach, y as isize - 2 * reach);
            let first_band = top.max(0) >> shift;
            let last_band = (top + 2 * reach).min(rows - 1) >> shift;
            for band in first_band..=last_band {
                corners[band as usize].push((left as i32, top as i32));
            }
            discs += 1;
        }

        let cells = self.cells.chunks_mut(rows_per_band * self.columns);
        thread::scope(|scope| {
            let stamp = &stamp;
            for (index, (band, corners)) in cells.zip(&corners).enumerate() {
                let first_row = (index * rows_per_band) as isize;
                let mut add = move || stamp.add_to(band, columns, first_row, corners);
                if discs < DISCS_PER_THREAD {
                    add();
                } else {
                    scope.spawn(add);
                }
            }
        });
        corners.iter_mut().for_each(Vec::clear);
        self.corners = corners;
    }
}

impl PartialEq for Coverage {
    fn eq(&self, other: &Self) -> bool {
        (self.columns, self.rows, &self.cells) == (other.columns, other.rows, &other.cells)
    }
}

/// The outline of one disc, as the share of each cell it covers.
struct Stamp {
    /// The number of cells along a side.
    side: usize,
    /// Row by row, `side` cells each.
    shares: Vec<f32>,
}

impl Stamp {
    /// Adds the stamp to `band` once for each top left corner in `corners`.
    ///
    /// `band` holds whole rows of `columns` cells, the first of which is row
    /// `first_row` of the grid. The parts of a stamp outside the band are left out.
    fn add_to(&self, band: &mut [f32], columns: isize, first_row: isize, corners: &[(i32, i32)]) {
        let side = self.side as isize;
        let last_row = first_row + band.len() as isize / columns;
        for &(left, top) in corners {
            let (left, top) = (left as isize, top as isize);
            let (first, last) = (left.max(0), (left + side).min(columns));
            for row in top.max(first_row)..(top + side).min(last_row) {
                let start = ((row - first_row) * columns + first) as usize;
                let cells = &mut band[start..start + (last - first) as usize];
                let shares = &self.shares[((row - top) * side + first - left) as usize..];
                for (cell, share) in cells.iter_mut().zip(shares) {
                    *cell += share;
                }
            }
        }
    }
}

/// Returns the share of each cell that a disc about the middle of the center cell covers.
///
/// The cells run row by row, `reach` cells to each side of the center cell.
fn shares(radius: f64, reach: isize) -> Vec<f32> {
    let offsets = || -reach..=reach;
    let sample =
        |cell: isize, step: usize| cell as f64 + (step as f64 + 0.5) / SAMPLES as f64 - 0.5;
    let share = |column: isize, row: isize| {
        let inside = (0..SAMPLES * SAMPLES).filter(|index| {
            let (x, y) = (
                sample(column, index % SAMPLES),
                sample(row, index / SAMPLES),
            );
            x * x + y * y <= radius * radius
        });
        inside.count() as f32 / (SAMPLES * SAMPLES) as f32
    };
    offsets()
        .flat_map(|row| offsets().map(move |column| share(column, row)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(coverage: &Coverage) -> f64 {
        coverage.cells().iter().map(|cell| f64::from(*cell)).sum()
    }

    #[test]
    fn a_disc_covers_about_its_area() {
        for radius in [1.5, 3.0, 4.25] {
            let mut coverage = Coverage::new(21, 21);
            coverage.add_discs([(10.5, 10.5)], radius);
            let area = std::f64::consts::PI * radius * radius;
            assert!(
                (total(&coverage) - area).abs() < 0.05 * area,
                "radius {radius}"
            );
        }
    }

    #[test]
    fn a_disc_is_the_same_wherever_its_center_falls_in_the_cell() {
        let at = |center: (f64, f64)| {
            let mut coverage = Coverage::new(9, 9);
            coverage.add_discs([center], 2.5);
            coverage
        };
        assert_eq!(at((4.0, 4.0)), at((4.99, 4.5)));
        assert_ne!(at((4.0, 4.0)), at((5.0, 4.0)));
    }

    #[test]
    fn discs_add_up() {
        let mut once = Coverage::new(9, 9);
        once.add_discs([(4.5, 4.5)], 2.0);
        let mut thrice = Coverage::new(9, 9);
        thrice.add_discs([(4.5, 4.5); 3], 2.0);
        let tripled: Vec<f32> = once.cells().iter().map(|cell| 3.0 * cell).collect();
        assert_eq!(thrice.cells(), tripled);
    }

    #[test]
    fn a_disc_over_the_edge_keeps_the_part_inside() {
        let mut inside = Coverage::new(12, 12);
        inside.add_discs([(6.5, 6.5)], 3.0);
        let mut corner = Coverage::new(12, 12);
        corner.add_discs([(0.5, 0.5), (11.5, 11.5), (-2.5, 6.5), (6.5, 14.5)], 3.0);
        let quarter = total(&inside) / 4.0;
        assert!(total(&corner) > 2.0 * quarter);
        assert!(total(&corner) < total(&inside) * 1.5);
        assert!(corner.cells()[0] == 1.0 && corner.cells()[143] == 1.0);
    }

    #[test]
    fn discs_far_outside_and_centers_that_are_not_finite_add_nothing() {
        let mut coverage = Coverage::new(8, 8);
        let nowhere = [
            (-3.0, 4.0),
            (4.0, 11.0),
            (1e300, 4.0),
            (f64::NAN, 4.0),
            (4.0, f64::INFINITY),
        ];
        coverage.add_discs(nowhere, 2.0);
        assert_eq!(total(&coverage), 0.0);
    }

    #[test]
    fn many_discs_on_several_threads_add_what_one_thread_adds() {
        let center = |step: usize| {
            (
                (step * 37 % 400) as f64 + 0.5,
                (step * 91 % 300) as f64 + 0.5,
            )
        };
        let centers: Vec<(f64, f64)> = (0..2 * DISCS_PER_THREAD).map(center).collect();
        let mut threaded = Coverage::new(400, 300);
        threaded.add_discs(centers.iter().copied(), 3.5);
        let mut alone = Coverage::new(400, 300);
        for few in centers.chunks(DISCS_PER_THREAD / 2) {
            alone.add_discs(few.iter().copied(), 3.5);
        }
        assert_eq!(threaded, alone);
    }

    #[test]
    fn a_radius_that_is_not_above_zero_adds_nothing() {
        let mut coverage = Coverage::new(8, 8);
        for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            coverage.add_discs([(4.5, 4.5)], radius);
        }
        assert_eq!(total(&coverage), 0.0);
        Coverage::new(0, 5).add_discs([(0.5, 0.5)], 2.0);
    }
}
