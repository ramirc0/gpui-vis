//! Shapes counted cell by cell, for charts with more marks than pixels.
//!
//! A scatter plot of a million dots costs the same to paint as an image of
//! the plot. [`Coverage`] counts how many dots lie over each pixel, and the
//! caller colors the cells and paints them as one image. [`Painting`] gives
//! each dot a color of its own, and [`Cells`] holds a grid of colors. All of
//! them end as a `Painting`, the pixels of the image. None touches the
//! window, so a chart can make its pixels on another thread.

use std::{num::NonZero, ops::Range, sync::Arc, thread};

use kurbo::{Point, Rect};

/// How many times a side of a cell is sampled to find the share a disc covers.
const SAMPLES: usize = 4;
/// The fewest discs that are worth more than one thread.
const DISCS_PER_THREAD: usize = 50_000;
const MOST_THREADS: usize = 8;
/// How finely a disc's center is placed inside a cell, along one axis. A disc that
/// snapped to the middle of its cell would jump as the view moves.
const STEPS_PER_CELL: isize = 4;
/// A disc to paint: the left and top cells of its square, the place of its center in its cell, and what it carries.
type Stamp<T> = (i32, i32, u8, T);
/// The fewest pixels that are worth more than one thread.
const PIXELS_PER_THREAD: usize = 100_000;
/// How finely a cell's coverage is told apart. Discs add sixteenths.
const STEPS_PER_DISC: f32 = 16.0;
/// The coverage past which a pixel is as opaque as it gets.
const DEEPEST: usize = 64;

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
    corners: Vec<Vec<Stamp<()>>>,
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

    /// Returns the grid as pixels of `color`, more opaque where more discs lie.
    ///
    /// A cell that one disc covers gets the color's opacity. Each further
    /// disc shows through as much as a second coat of the same paint would,
    /// so discs that overlap darken as translucent dots do. A clear pixel
    /// keeps the color with no opacity, which keeps the rims clean when the
    /// image is stretched.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Coverage;
    ///
    /// let mut coverage = Coverage::new(3, 1);
    /// coverage.add_discs([(0.5, 0.5), (0.5, 0.5)], 0.5);
    /// let pixels = coverage.painted([10, 20, 30, 128]).into_pixels();
    /// assert_eq!(pixels[..3], [10, 20, 30]);
    /// assert!(pixels[3] > 128);
    /// assert_eq!(pixels[8..], [10, 20, 30, 0]);
    /// ```
    pub fn painted(&self, color: [u8; 4]) -> Painting {
        let whole = f32::from(color[3]) / 255.0;
        let opacity = |step: usize| {
            let discs = step as f32 / STEPS_PER_DISC;
            let seen_through =
                (1.0 - whole * discs.min(1.0)) * (1.0 - whole).powf((discs - 1.0).max(0.0));
            ((1.0 - seen_through).clamp(0.0, 1.0) * 255.0).round() as u8
        };
        let deepest = DEEPEST * STEPS_PER_DISC as usize;
        let opacities: Vec<u8> = (0..=deepest).map(opacity).collect();
        let mut pixels = [color[0], color[1], color[2], 0].repeat(self.cells.len());
        let per_thread = pixels_per_thread(self.cells.len());
        thread::scope(|scope| {
            let opacities = &opacities;
            let parts = pixels
                .chunks_mut(4 * per_thread)
                .zip(self.cells.chunks(per_thread));
            for (pixels, cells) in parts {
                let mut color = move || {
                    for (pixel, discs) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(cells) {
                        let step = (discs * STEPS_PER_DISC).round() as usize;
                        pixel[3] = opacities[step.min(deepest)];
                    }
                };
                if per_thread == self.cells.len() {
                    color();
                } else {
                    scope.spawn(color);
                }
            }
        });
        Painting {
            columns: self.columns,
            rows: self.rows,
            pixels,
            scaled: false,
        }
    }

    /// Adds a disc of `radius` cells about each center.
    ///
    /// A center moves to the nearest quarter of a cell first, so a disc is
    /// one of sixteen outlines and costs a few additions. Cells at the rim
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
    /// coverage.add_discs([(2.45, 2.55)], 1.5);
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
    /// Four bytes per pixel, row by row.
    pixels: Vec<u8>,
    /// Whether the color bytes are scaled by the opacity, which painting one disc over another needs.
    scaled: bool,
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
            scaled: true,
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
    /// [`Coverage::add_discs`], a center moves to the nearest quarter of a pixel, a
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
        if !self.scaled {
            for pixel in self.pixels.as_chunks_mut::<4>().0 {
                let opacity = u32::from(pixel[3]);
                let scaled = |whole: u8| ((u32::from(whole) * opacity + 127) / 255) as u8;
                *pixel = [
                    scaled(pixel[0]),
                    scaled(pixel[1]),
                    scaled(pixel[2]),
                    pixel[3],
                ];
            }
            self.scaled = true;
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

    /// Returns the painting with its last step done, so that [`Painting::into_pixels`] costs nothing.
    ///
    /// The step is a pass over every pixel that discs were painted on. A
    /// chart that makes its painting on another thread calls this there, and
    /// the thread that draws only hands the pixels on.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Painting;
    ///
    /// let mut painting = Painting::new(2, 1);
    /// painting.add_discs([((1.5, 0.5), [200, 100, 50, 255])], 0.75);
    /// let pixels = painting.clone().into_pixels();
    /// assert_eq!(painting.finished().into_pixels(), pixels);
    /// ```
    pub fn finished(mut self) -> Self {
        let scaled = if self.scaled {
            &mut self.pixels[..]
        } else {
            &mut []
        };
        for pixel in scaled.as_chunks_mut::<4>().0 {
            let opacity = u32::from(pixel[3]);
            if opacity > 0 && opacity < 255 {
                let whole =
                    |scaled: u8| ((u32::from(scaled) * 255 + opacity / 2) / opacity).min(255) as u8;
                *pixel = [whole(pixel[0]), whole(pixel[1]), whole(pixel[2]), pixel[3]];
            }
        }
        self.scaled = false;
        self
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
    pub fn into_pixels(self) -> Vec<u8> {
        self.finished().pixels
    }
}

/// A grid of colored cells, such as a heatmap, kept ready to become pixels.
///
/// A chart with a million cells cannot draw a rectangle each. It makes a
/// `Cells` once and paints it anew, at the size of the plot, whenever the
/// view changes. A clone shares the colors.
///
/// A color is four bytes, as in [`Painting`].
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::raster::Cells;
/// use kurbo::Rect;
///
/// let (dark, light) = ([0, 0, 0, 255], [255, 255, 255, 255]);
/// let cells = Cells::new(2, [dark, light, light, dark]);
/// assert_eq!((cells.columns(), cells.rows()), (2, 2));
/// let pixels = cells.painted(4, 4, Rect::new(0.0, 0.0, 4.0, 4.0)).into_pixels();
/// assert_eq!(pixels[..16], [dark, dark, light, light].concat());
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Cells {
    columns: usize,
    rows: usize,
    /// Row by row, the top row first.
    colors: Arc<[[u8; 4]]>,
}

impl Cells {
    /// Returns a grid of `columns` cells per row, filled row by row from `colors`, the top row first.
    ///
    /// Colors past the last full row are left out. Zero columns give an empty grid.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    ///
    /// let cells = Cells::new(2, [[255, 0, 0, 255]; 5]);
    /// assert_eq!((cells.columns(), cells.rows()), (2, 2));
    /// ```
    pub fn new(columns: usize, colors: impl IntoIterator<Item = [u8; 4]>) -> Self {
        let mut colors: Vec<[u8; 4]> = colors.into_iter().collect();
        let rows = colors.len().checked_div(columns).unwrap_or(0);
        colors.truncate(columns * rows);
        Self {
            columns,
            rows,
            colors: colors.into(),
        }
    }

    /// Returns the number of columns.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    ///
    /// assert_eq!(Cells::new(4, [[0; 4]; 12]).columns(), 4);
    /// ```
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the number of rows.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    ///
    /// assert_eq!(Cells::new(4, [[0; 4]; 12]).rows(), 3);
    /// ```
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Returns `columns` by `rows` pixels that show the grid stretched over `over`.
    ///
    /// `over` is in pixels of the result, and the top row of cells is at its
    /// top. A pixel takes the mean color of the cells it touches, so cells
    /// smaller than a pixel blend and larger ones keep a sharp edge. A pixel
    /// outside `over` is clear. The time taken follows the pixels or the
    /// cells in view, whichever are more.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    /// use kurbo::Rect;
    ///
    /// let cells = Cells::new(2, [[0, 0, 0, 255], [255, 255, 255, 255]]);
    /// let small = cells.painted(1, 1, Rect::new(0.0, 0.0, 1.0, 1.0)).into_pixels();
    /// assert_eq!(small, [128, 128, 128, 255]);
    /// let aside = cells.painted(4, 1, Rect::new(2.0, 0.0, 4.0, 1.0)).into_pixels();
    /// assert_eq!(aside[..8], [0; 8]);
    /// ```
    pub fn painted(&self, columns: usize, rows: usize, over: Rect) -> Painting {
        let over = over.abs();
        let across = touched(columns, over.x0, over.width(), self.columns);
        let down = touched(rows, over.y0, over.height(), self.rows);
        let mut pixels = vec![0; 4 * columns * rows];
        let rows_per_thread = (pixels_per_thread(columns * rows) / columns.max(1)).max(1);
        let bands = pixels.chunks_mut((4 * columns * rows_per_thread).max(1));
        thread::scope(|scope| {
            let across = &across;
            for (band, down) in bands.zip(down.chunks(rows_per_thread)) {
                let mut color = move || {
                    let lines = band.chunks_mut((4 * columns).max(1));
                    for (line, cell_rows) in lines.zip(down) {
                        let line = line.as_chunks_mut::<4>().0.iter_mut();
                        for (pixel, cell_columns) in line.zip(across) {
                            *pixel = self.mean(cell_columns.clone(), cell_rows.clone());
                        }
                    }
                };
                if rows_per_thread >= rows {
                    color();
                } else {
                    scope.spawn(color);
                }
            }
        });
        Painting {
            columns,
            rows,
            pixels,
            scaled: false,
        }
    }

    /// Returns the mean color of the cells in `columns` and `rows`, or a clear pixel for no cells.
    fn mean(&self, columns: Range<usize>, rows: Range<usize>) -> [u8; 4] {
        let count = (columns.len() * rows.len()) as u32;
        if count == 1 {
            return self.colors[rows.start * self.columns + columns.start];
        }
        if count == 0 {
            return [0; 4];
        }
        let mut sums = [0u32; 4];
        for row in rows {
            let start = row * self.columns;
            for color in &self.colors[start + columns.start..start + columns.end] {
                for (sum, channel) in sums.iter_mut().zip(color) {
                    *sum += u32::from(*channel);
                }
            }
        }
        sums.map(|sum| ((sum + count / 2) / count) as u8)
    }
}

/// Returns, for each of `pixels` pixels, the cells it touches along one axis.
///
/// `count` cells lie side by side from `start`, over `length` pixels. A pixel
/// that touches no cell gets an empty range.
fn touched(pixels: usize, start: f64, length: f64, count: usize) -> Vec<Range<usize>> {
    let cells_per_pixel = count as f64 / length;
    let cell_at = |pixel: f64| ((pixel - start) * cells_per_pixel).clamp(0.0, count as f64);
    let touches = |pixel: usize| {
        let (from, to) = (cell_at(pixel as f64), cell_at(pixel as f64 + 1.0));
        // A cell edge inside the pixel's first or last hundredth does not count as a touch.
        let (first, last) = ((from + 0.01).floor() as usize, (to - 0.01).ceil() as usize);
        if to > from {
            first..last.max(first + 1).min(count)
        } else {
            0..0
        }
    };
    if length > 0.0 && length.is_finite() && start.is_finite() {
        (0..pixels).map(touches).collect()
    } else {
        vec![0..0; pixels]
    }
}

/// Returns how many of `pixels` pixels each thread colors: all of them when they are few.
fn pixels_per_thread(pixels: usize) -> usize {
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    if pixels < 2 * PIXELS_PER_THREAD {
        pixels.max(1)
    } else {
        pixels.div_ceil(threads.min(MOST_THREADS))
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
    stamps: Vec<Vec<Stamp<T>>>,
    discs: usize,
}

impl<T: Copy + Sync> Bands<T> {
    /// Sorts the stamps of `discs` that touch a grid of `columns` by `rows` cells.
    ///
    /// A center moves to the nearest quarter of a cell, and its stamp reaches
    /// `reach` cells to each side of its cell. `stamps` is reused for its memory.
    fn sorted(
        columns: usize,
        rows: usize,
        reach: isize,
        discs: impl Iterator<Item = (Point, T)>,
        mut stamps: Vec<Vec<Stamp<T>>>,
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
        // so cutting off a fraction is the floor. `f64::floor` is a call on x86-64.
        let (moved, span) = (reach as f64, (2 * reach) as f64);
        let steps = STEPS_PER_CELL as f64;
        let (across, down) = (columns as f64 + span, rows as f64 + span);
        for (center, carried) in discs {
            let (x, y) = (center.x + moved, center.y + moved);
            if !(x >= 0.0 && x < across && y >= 0.0 && y < down) {
                continue;
            }
            // The center, to the nearest step of a cell: the cell and the step inside it.
            let (x, y) = ((x * steps + 0.5) as isize, (y * steps + 0.5) as isize);
            let step = (y % STEPS_PER_CELL) * STEPS_PER_CELL + x % STEPS_PER_CELL;
            let (left, top) = (
                x / STEPS_PER_CELL - 2 * reach,
                y / STEPS_PER_CELL - 2 * reach,
            );
            let first_band = top.max(0) >> shift;
            let last_band = (top + 2 * reach).min(rows as isize - 1) >> shift;
            for band in first_band..=last_band {
                stamps[band as usize].push((left as i32, top as i32, step as u8, carried));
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
    /// row's first share in what [`shares`] returns, and what the disc carries.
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
                    for &(left, top, step, carried) in stamps {
                        let (left, top) = (left as isize, top as isize);
                        let (first, last) = (left.max(0), (left + side).min(columns));
                        for row in top.max(first_row)..(top + side).min(last_row) {
                            let start = (row - first_row) as usize * row_length;
                            let covered = per_cell * first as usize..per_cell * last as usize;
                            let in_stamp = ((row - top) * side + first - left) as usize;
                            let first_share = step as usize * (side * side) as usize + in_stamp;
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

/// Returns the share of each cell that a disc covers, for each place of its center in the center cell.
///
/// The center lies a whole number of steps from the cell's left and top
/// edges, [`STEPS_PER_CELL`] to a cell. The places run row by row, and so do
/// the cells of each, `reach` cells to each side of the center cell.
fn shares(radius: f64, reach: isize) -> Vec<f32> {
    let offsets = || -reach..=reach;
    let steps = || 0..STEPS_PER_CELL;
    // From the middle of the center cell to the disc's center.
    let off_middle = |step: isize| step as f64 / STEPS_PER_CELL as f64 - 0.5;
    let sample =
        |cell: isize, step: usize| cell as f64 + (step as f64 + 0.5) / SAMPLES as f64 - 0.5;
    let share = move |column: isize, row: isize, across: f64, down: f64| {
        let inside = (0..SAMPLES * SAMPLES).filter(|index| {
            let x = sample(column, index % SAMPLES) - across;
            let y = sample(row, index / SAMPLES) - down;
            x * x + y * y <= radius * radius
        });
        inside.count() as f32 / (SAMPLES * SAMPLES) as f32
    };
    let places = steps().flat_map(|down| steps().map(move |across| (across, down)));
    let stamp = |(across, down): (isize, isize)| {
        let (across, down) = (off_middle(across), off_middle(down));
        let cells = offsets().flat_map(move |row| offsets().map(move |column| (column, row)));
        cells.map(move |(column, row)| share(column, row, across, down))
    };
    places.flat_map(stamp).collect()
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
    fn a_disc_follows_its_center_by_quarters_of_a_cell() {
        let at = |center: (f64, f64)| {
            let mut coverage = Coverage::new(9, 9);
            coverage.add_discs([center], 2.5);
            coverage
        };
        // Where the weight of the disc lies along x.
        let balance = |coverage: &Coverage| {
            let weighted = coverage.cells().iter().enumerate();
            let moment: f64 = weighted
                .map(|(cell, share)| ((cell % 9) as f64 + 0.5) * f64::from(*share))
                .sum();
            moment / total(coverage)
        };
        assert_eq!(at((4.5, 4.5)), at((4.55, 4.45)));
        assert_ne!(at((4.5, 4.5)), at((4.75, 4.5)));
        for center in [4.0, 4.25, 4.5, 4.75, 5.0] {
            let disc = at((center, 4.5));
            assert!((balance(&disc) - center).abs() < 0.02, "center {center}");
            assert!((total(&disc) - total(&at((4.5, 4.5)))).abs() < 0.5);
        }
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
    fn a_painted_cell_is_as_opaque_as_that_many_coats_of_the_color() {
        let mut coverage = Coverage::new(4, 1);
        coverage.add_discs([(1.5, 0.5), (2.5, 0.5), (2.5, 0.5)], 0.75);
        // One disc covers its cell and a quarter of each neighbor.
        assert_eq!(coverage.cells(), [0.25, 1.5, 2.25, 0.5]);
        let pixels = coverage.painted([255, 0, 0, 128]).into_pixels();
        let half = 128.0 / 255.0f32;
        let opacity = |coats: f32| (255.0 * (1.0 - (1.0 - half).powf(coats))).round() as u8;
        assert_eq!(pixel(&pixels, 4, 1, 0), [255, 0, 0, opacity(1.5)]);
        assert_eq!(pixel(&pixels, 4, 2, 0), [255, 0, 0, opacity(2.25)]);
        // Less than one disc is a share of one coat.
        assert_eq!(pixel(&pixels, 4, 0, 0), [255, 0, 0, 32]);
        assert_eq!(pixel(&pixels, 4, 3, 0), [255, 0, 0, 64]);
    }

    #[test]
    fn a_clear_painted_cell_keeps_the_color_and_an_opaque_color_stays_smooth() {
        let mut coverage = Coverage::new(4, 1);
        coverage.add_discs([(1.5, 0.5)], 0.75);
        let pixels = coverage.painted([0, 128, 255, 255]).into_pixels();
        assert_eq!(pixel(&pixels, 4, 3, 0), [0, 128, 255, 0]);
        assert_eq!(pixel(&pixels, 4, 1, 0), [0, 128, 255, 255]);
        assert_eq!(pixel(&pixels, 4, 0, 0), [0, 128, 255, 64]);
    }

    #[test]
    fn discs_can_be_painted_over_painted_coverage() {
        let mut coverage = Coverage::new(9, 1);
        coverage.add_discs([(1.5, 0.5)], 1.0);
        let mut painting = coverage.painted([200, 100, 0, 255]);
        painting.add_discs([((7.5, 0.5), [0, 0, 250, 255])], 1.0);
        let pixels = painting.into_pixels();
        assert_eq!(pixel(&pixels, 9, 1, 0), [200, 100, 0, 255]);
        assert_eq!(pixel(&pixels, 9, 7, 0), [0, 0, 250, 255]);
        assert_eq!(pixel(&pixels, 9, 4, 0)[3], 0);
    }

    #[test]
    fn a_pixel_touches_the_cells_it_overlaps() {
        // Four cells over eight pixels from pixel 2: each cell is two pixels wide.
        let wide = touched(12, 2.0, 8.0, 4);
        assert_eq!(wide[..3], [0..0, 0..0, 0..1]);
        assert_eq!(wide[3..6], [0..1, 1..2, 1..2]);
        assert_eq!(wide[9..], [3..4, 0..0, 0..0]);
        // Eight cells over four pixels: each pixel holds two cells.
        assert_eq!(touched(4, 0.0, 4.0, 8), [0..2, 2..4, 4..6, 6..8]);
        // Two cells over three pixels: the middle pixel lies on both.
        assert_eq!(touched(3, 0.0, 3.0, 2), [0..1, 0..2, 1..2]);
        assert_eq!(touched(2, 0.0, 0.0, 4), [0..0, 0..0]);
        assert_eq!(touched(2, f64::NAN, 4.0, 4), [0..0, 0..0]);
    }

    #[test]
    fn large_cells_keep_their_color_and_small_ones_blend() {
        let (dark, light) = ([0, 0, 0, 255], [255, 255, 255, 255]);
        let cells = Cells::new(2, [dark, light, light, dark]);

        let large = cells
            .painted(4, 4, Rect::new(0.0, 0.0, 4.0, 4.0))
            .into_pixels();
        assert_eq!(large[..16], [dark, dark, light, light].concat());
        assert_eq!(large[48..], [light, light, dark, dark].concat());

        let small = cells
            .painted(1, 1, Rect::new(0.0, 0.0, 1.0, 1.0))
            .into_pixels();
        assert_eq!(small, [128, 128, 128, 255]);

        let aside = cells
            .painted(4, 2, Rect::new(2.0, 0.0, 4.0, 2.0))
            .into_pixels();
        assert_eq!(aside[..16], [[0; 4], [0; 4], dark, light].concat());
        assert_eq!(aside[16..], [[0; 4], [0; 4], light, dark].concat());
    }

    #[test]
    fn many_cells_on_several_threads_match_the_cells() {
        let side = 600;
        let cells = Cells::new(
            side,
            (0..side * side).map(|cell| [0, (cell % 251) as u8, 0, 255]),
        );
        let whole = Rect::new(0.0, 0.0, side as f64, side as f64);
        let pixels = cells.painted(side, side, whole).into_pixels();
        let shades = pixels.as_chunks::<4>().0.iter().enumerate();
        assert_eq!(pixels.len(), 4 * side * side);
        assert!(
            shades
                .into_iter()
                .all(|(cell, pixel)| *pixel == [0, (cell % 251) as u8, 0, 255])
        );
    }

    #[test]
    fn colors_past_the_last_full_row_are_left_out() {
        let cells = Cells::new(3, [[9; 4]; 8]);
        assert_eq!(
            (cells.columns(), cells.rows(), cells.colors.len()),
            (3, 2, 6)
        );
        let none = Cells::new(0, [[9; 4]; 8]);
        assert_eq!((none.columns(), none.rows()), (0, 0));
        assert_eq!(
            none.painted(2, 1, Rect::new(0.0, 0.0, 2.0, 1.0))
                .into_pixels(),
            [0; 8]
        );
    }

    #[test]
    fn a_finished_painting_can_be_painted_on_again() {
        let mut painting = Painting::new(9, 1);
        painting.add_discs([((1.5, 0.5), [200, 100, 0, 255])], 1.0);
        let mut again = painting.clone().finished();
        let more = [((7.5, 0.5), [0, 0, 250, 255])];
        painting.add_discs(more, 1.0);
        again.add_discs(more, 1.0);
        assert_eq!(again.into_pixels(), painting.into_pixels());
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
