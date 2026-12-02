//! Shapes counted cell by cell, for charts with more marks than pixels.
//!
//! A scatter plot of a million dots costs the same to paint as an image of
//! the plot. [`Coverage`] counts how many dots lie over each pixel, and the
//! caller colors the cells and paints them as one image. [`Painting`] gives
//! each dot a color of its own.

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
    /// The stamps of the last discs added, emptied. Kept for their memory.
    corners: Vec<Vec<(i32, i32, ())>>,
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
        let shares = shares(radius, reach);
        let centers = centers.into_iter().map(|center| (center.into(), ()));
        let kept = std::mem::take(&mut self.corners);
        let mut bands = Bands::sorted(self.columns, self.rows, reach, centers, kept);
        bands.paint(&mut self.cells, 1, |cells, first_share, ()| {
            for (cell, share) in cells.iter_mut().zip(&shares[first_share..]) {
                *cell += share;
            }
        });
        bands.stamps.iter_mut().for_each(Vec::clear);
        self.corners = bands.stamps;
    }
}

impl PartialEq for Coverage {
    fn eq(&self, other: &Self) -> bool {
        (self.columns, self.rows, &self.cells) == (other.columns, other.rows, &other.cells)
    }
}

/// A grid of pixels on which discs are painted, each over the ones before it.
///
/// Where [`Coverage`] counts discs of one color, a `Painting` gives each
/// disc its own. A later disc covers an earlier one, as dots drawn one by
/// one do, so the order of the discs shows.
///
/// A color is four bytes. The last is the opacity, and the order of the
/// other three is the caller's.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::raster::Painting;
///
/// let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
/// let mut painting = Painting::new(5, 1);
/// painting.add_discs([((0.5, 0.5), red), ((3.5, 0.5), red), ((3.5, 0.5), blue)], 0.75);
/// let pixels = painting.into_pixels();
/// assert_eq!(pixels[..4], red);
/// assert_eq!(pixels[12..16], blue);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Painting {
    columns: usize,
    rows: usize,
    /// Four bytes per pixel, row by row. The color bytes are scaled by the opacity until the painting is done.
    pixels: Vec<u8>,
}

impl Painting {
    /// Returns a clear painting of `columns` by `rows` pixels.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Painting;
    ///
    /// let painting = Painting::new(4, 2);
    /// assert_eq!((painting.columns(), painting.rows()), (4, 2));
    /// assert_eq!(painting.into_pixels(), [0; 32]);
    /// ```
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            columns,
            rows,
            pixels: vec![0; 4 * columns * rows],
        }
    }

    /// Returns the number of columns.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Painting;
    ///
    /// assert_eq!(Painting::new(800, 600).columns(), 800);
    /// ```
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the number of rows.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Painting;
    ///
    /// assert_eq!(Painting::new(800, 600).rows(), 600);
    /// ```
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Paints a disc of `radius` pixels about each center, in its color, in the order given.
    ///
    /// A disc covers what lies under it as far as its opacity goes. Its rim
    /// blends by the share of each pixel it covers. As in
    /// [`Coverage::add_discs`], a center moves to the middle of its pixel, a
    /// center that is not finite is skipped, and a radius that is not above
    /// zero paints nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Painting;
    ///
    /// let mut painting = Painting::new(5, 5);
    /// painting.add_discs([((2.5, 2.5), [10, 20, 30, 255])], 1.5);
    /// let pixels = painting.into_pixels();
    /// let pixel = |column: usize, row: usize| &pixels[4 * (5 * row + column)..][..4];
    /// assert_eq!(pixel(2, 2), [10, 20, 30, 255]);
    /// assert_eq!(pixel(1, 2), [10, 20, 30, 255]);
    /// assert_eq!(pixel(0, 2), [0, 0, 0, 0]);
    /// assert!(pixel(1, 1)[3] > 0 && pixel(1, 1)[3] < 255);
    /// ```
    pub fn add_discs(
        &mut self,
        discs: impl IntoIterator<Item = (impl Into<Point>, [u8; 4])>,
        radius: f64,
    ) {
        if !(radius > 0.0 && radius.is_finite()) || self.pixels.is_empty() {
            return;
        }
        let reach = radius.ceil() as isize;
        // In 256ths, so that a pixel inside the disc takes the color as it is.
        let shares: Vec<u32> = shares(radius, reach)
            .into_iter()
            .map(|share| (share * 256.0) as u32)
            .collect();
        let discs = discs
            .into_iter()
            .map(|(center, color)| (center.into(), color));
        let bands = Bands::sorted(self.columns, self.rows, reach, discs, Vec::new());
        bands.paint(&mut self.pixels, 4, |pixels, first_share, color| {
            let opacity = (u32::from(color[3]) * 256 + 127) / 255;
            let pixels = pixels.as_chunks_mut::<4>().0.iter_mut();
            for (pixel, share) in pixels.zip(&shares[first_share..]) {
                let over = (share * opacity) >> 8;
                let mix = |above: u8, below: u8| {
                    ((u32::from(above) * over + u32::from(below) * (256 - over)) >> 8) as u8
                };
                *pixel = [
                    mix(color[0], pixel[0]),
                    mix(color[1], pixel[1]),
                    mix(color[2], pixel[2]),
                    mix(255, pixel[3]),
                ];
            }
        });
    }

    /// Returns the pixels row by row, four bytes each, the top row first.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Painting;
    ///
    /// let mut painting = Painting::new(2, 1);
    /// painting.add_discs([((1.5, 0.5), [200, 100, 50, 255])], 0.75);
    /// assert_eq!(painting.into_pixels()[4..], [200, 100, 50, 255]);
    /// ```
    pub fn into_pixels(mut self) -> Vec<u8> {
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            let opacity = u32::from(pixel[3]);
            if opacity > 0 && opacity < 255 {
                let whole =
                    |scaled: u8| ((u32::from(scaled) * 255 + opacity / 2) / opacity).min(255) as u8;
                *pixel = [whole(pixel[0]), whole(pixel[1]), whole(pixel[2]), pixel[3]];
            }
        }
        self.pixels
    }
}

/// The stamps of one call, sorted into bands of rows that threads can paint apart.
///
/// A stamp is the square of cells about a disc. It is kept as its top left
/// cell and what the disc carries, such as a color.
struct Bands<T> {
    columns: usize,
    rows_per_band: usize,
    /// The number of cells along a side of a stamp.
    side: usize,
    /// Per band, in the order the discs came. A stamp over two bands is in both.
    stamps: Vec<Vec<(i32, i32, T)>>,
    discs: usize,
}

impl<T: Copy + Sync> Bands<T> {
    /// Sorts the stamps of `discs` that touch a grid of `columns` by `rows` cells.
    ///
    /// A center moves to the middle of its cell, and its stamp reaches `reach`
    /// cells to each side. `stamps` is reused for its memory.
    fn sorted(
        columns: usize,
        rows: usize,
        reach: isize,
        discs: impl Iterator<Item = (Point, T)>,
        mut stamps: Vec<Vec<(i32, i32, T)>>,
    ) -> Self {
        // Bands of rows share no cell, so each can have a thread of its own.
        let threads = thread::available_parallelism().map_or(1, NonZero::get);
        let most_bands = threads.min(MOST_THREADS).min(rows);
        // A power of two, so that the band of a row is a shift. A division per disc costs more.
        let rows_per_band = rows.div_ceil(most_bands).next_power_of_two();
        let shift = rows_per_band.trailing_zeros();
        stamps.resize_with(rows.div_ceil(rows_per_band), Vec::new);
        let mut count = 0;
        // Moved by the reach, a center that can touch the grid is not negative,
        // so cutting off its fraction is the floor. `f64::floor` is a call on x86-64.
        let (moved, span) = (reach as f64, (2 * reach) as f64);
        let (across, down) = (columns as f64 + span, rows as f64 + span);
        for (center, carried) in discs {
            let (x, y) = (center.x + moved, center.y + moved);
            if !(x >= 0.0 && x < across && y >= 0.0 && y < down) {
                continue;
            }
            let (left, top) = (x as isize - 2 * reach, y as isize - 2 * reach);
            let first_band = top.max(0) >> shift;
            let last_band = (top + 2 * reach).min(rows as isize - 1) >> shift;
            for band in first_band..=last_band {
                stamps[band as usize].push((left as i32, top as i32, carried));
            }
            count += 1;
        }
        Self {
            columns,
            rows_per_band,
            side: (2 * reach + 1) as usize,
            stamps,
            discs: count,
        }
    }

    /// Calls `paint` for each row of each stamp that lies in the grid.
    ///
    /// `cells` holds the grid row by row, `per_cell` values for each cell.
    /// `paint` gets the values of the cells the row covers, the index of the
    /// row's first share in a stamp, and what the disc carries.
    fn paint<C: Send>(
        &self,
        cells: &mut [C],
        per_cell: usize,
        paint: impl Fn(&mut [C], usize, T) + Sync,
    ) {
        let (columns, side) = (self.columns as isize, self.side as isize);
        let row_length = per_cell * self.columns;
        let bands = cells.chunks_mut(self.rows_per_band * row_length);
        thread::scope(|scope| {
            let paint = &paint;
            for (index, (band, stamps)) in bands.zip(&self.stamps).enumerate() {
                let first_row = (index * self.rows_per_band) as isize;
                let last_row = first_row + (band.len() / row_length) as isize;
                let mut paint_band = move || {
                    for &(left, top, carried) in stamps {
                        let (left, top) = (left as isize, top as isize);
                        let (first, last) = (left.max(0), (left + side).min(columns));
                        for row in top.max(first_row)..(top + side).min(last_row) {
                            let start = (row - first_row) as usize * row_length;
                            let covered = per_cell * first as usize..per_cell * last as usize;
                            let first_share = ((row - top) * side + first - left) as usize;
                            paint(&mut band[start..][covered], first_share, carried);
                        }
                    }
                };
                if self.discs < DISCS_PER_THREAD {
                    paint_band();
                } else {
                    scope.spawn(paint_band);
                }
            }
        });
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

    fn pixel(pixels: &[u8], columns: usize, column: usize, row: usize) -> [u8; 4] {
        let start = 4 * (columns * row + column);
        [0, 1, 2, 3].map(|channel| pixels[start + channel])
    }

    #[test]
    fn a_later_disc_covers_an_earlier_one() {
        let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
        let mut painting = Painting::new(9, 5);
        painting.add_discs([((2.5, 2.5), red), ((5.5, 2.5), blue)], 2.5);
        let pixels = painting.into_pixels();
        assert_eq!(pixel(&pixels, 9, 1, 2), red);
        assert_eq!(pixel(&pixels, 9, 4, 2), blue);
        assert_eq!(pixel(&pixels, 9, 7, 2), blue);

        let mut reversed = Painting::new(9, 5);
        reversed.add_discs([((5.5, 2.5), blue), ((2.5, 2.5), red)], 2.5);
        assert_eq!(pixel(&reversed.into_pixels(), 9, 4, 2), red);
    }

    #[test]
    fn a_translucent_disc_lets_the_one_below_show() {
        let mut painting = Painting::new(3, 3);
        painting.add_discs(
            [
                ((1.5, 1.5), [200, 0, 0, 255]),
                ((1.5, 1.5), [0, 100, 0, 128]),
            ],
            1.0,
        );
        let [first, second, third, opacity] = pixel(&painting.into_pixels(), 3, 1, 1);
        assert!((99..=101).contains(&first) && (49..=51).contains(&second));
        assert_eq!((third, opacity), (0, 255));
    }

    #[test]
    fn a_rim_keeps_its_color_at_part_of_the_opacity() {
        let mut painting = Painting::new(7, 7);
        painting.add_discs([((3.5, 3.5), [40, 80, 120, 255])], 2.5);
        let pixels = painting.into_pixels();
        let [first, second, third, opacity] = pixel(&pixels, 7, 1, 1);
        assert!(opacity > 0 && opacity < 255, "the opacity is {opacity}");
        assert!(first.abs_diff(40) <= 2 && second.abs_diff(80) <= 2 && third.abs_diff(120) <= 2);
        assert_eq!(pixel(&pixels, 7, 0, 0), [0; 4]);
    }

    #[test]
    fn many_colored_discs_on_several_threads_paint_what_one_thread_paints() {
        let disc = |step: usize| {
            let center = (
                (step * 37 % 400) as f64 + 0.5,
                (step * 91 % 300) as f64 + 0.5,
            );
            (
                center,
                [
                    (step % 251) as u8,
                    (step % 241) as u8,
                    (step % 239) as u8,
                    255,
                ],
            )
        };
        let discs: Vec<_> = (0..2 * DISCS_PER_THREAD).map(disc).collect();
        let mut threaded = Painting::new(400, 300);
        threaded.add_discs(discs.iter().copied(), 3.5);
        let mut alone = Painting::new(400, 300);
        for few in discs.chunks(DISCS_PER_THREAD / 2) {
            alone.add_discs(few.iter().copied(), 3.5);
        }
        assert_eq!(threaded, alone);
    }

    #[test]
    fn discs_outside_a_painting_and_empty_paintings_are_left_alone() {
        let mut painting = Painting::new(4, 4);
        let color = [1, 2, 3, 255];
        painting.add_discs([((-9.0, 1.0), color), ((f64::NAN, 1.0), color)], 2.0);
        painting.add_discs([((1.5, 1.5), color)], 0.0);
        assert_eq!(painting.into_pixels(), [0; 64]);
        Painting::new(0, 3).add_discs([((0.5, 0.5), color)], 2.0);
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
