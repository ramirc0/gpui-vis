//! Shapes counted cell by cell, for charts with more marks than pixels.
//!
//! A scatter plot of a million dots costs the same to paint as an image of
//! the plot. [`Coverage`] counts how many dots lie over each pixel, and the
//! caller colors the cells and paints them as one image. [`Painting`] gives
//! each dot a color of its own, and [`Cells`] holds a grid of numbers. All of
//! them end as a `Painting`, the pixels of the image. None touches the
//! window, so a chart can make its pixels on another thread.

use std::{num::NonZero, ops::Range, sync::Arc, thread};

use kurbo::{Point, Rect, Vec2};

/// The fewest points that get levels of detail. Fewer are quick to paint one by one.
const LEAST_FOR_LEVELS: usize = 1 << 21;
/// How many points to a cell make a crowd, for which one dot may stand.
///
/// A level is used where a dot's radius reaches at least from the middle of
/// a cell to its corners, so a dot covers at least 1.57 times the cell.
/// Four dots to a cell at random places then leave 0.2% of the cell bare,
/// so one dot in its middle shows what they would.
const CROWD: usize = 4;
/// How far past the corners of its cell the disc of a crowd reaches, in pixels.
///
/// Discs that only meet at a corner cover the pixel there in part, each by
/// its rim, and the parts do not add up to the whole. A row of such cells
/// shows as a line of lighter pixels. A pixel is 0.71 from middle to corner.
const SEAM: f64 = 0.75;
/// The coarsest and the finest level have this many cells along each side of the points'
/// extent, as a power of two. Between two such grids lies one with half as many rows.
const COARSEST_LEVEL: u32 = 6;
/// A level counts the points of each cell in a byte, 67 MB at this size, while it is made.
const FINEST_LEVEL: u32 = 13;
/// The grid in which the points are sorted once for all levels, as a power of two.
const FINEST_GRID: u32 = 16;
/// How many times a side of a cell is sampled to find the share a disc covers.
const SAMPLES: usize = 4;
/// The fewest discs that are worth more than one thread.
const DISCS_PER_THREAD: usize = 50_000;
const MOST_THREADS: usize = 8;
/// The cores a painting leaves alone. A chart is painted beside the thread that draws
/// the window and beside the compositor, and their frames are late when every core is taken.
const SPARE_CORES: usize = 2;
/// How finely a disc's center is placed inside a cell, along one axis. A disc that
/// snapped to the middle of its cell would jump as the view moves.
const STEPS_PER_CELL: isize = 4;
/// A disc to paint: the left and top cells of its square, the place of its center in its cell, and what it carries.
type Stamp<T> = (i32, i32, u8, T);
/// The longer side of the coarsest copy of a grid of cells. A view never needs fewer cells than this.
const SMALLEST_LEVEL: usize = 64;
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
    corners: Vec<Stamp<()>>,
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
            cells: zeros(columns * rows),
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
        self.cells.truncate(columns * rows);
        clear(&mut self.cells);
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
        // Each thread writes its pixels whole, so the fresh memory is first touched on many threads.
        let mut pixels = vec![0; 4 * self.cells.len()];
        let per_thread = pixels_per_thread(self.cells.len());
        thread::scope(|scope| {
            let opacities = &opacities;
            let parts = pixels
                .chunks_mut(4 * per_thread)
                .zip(self.cells.chunks(per_thread));
            for (pixels, cells) in parts {
                let mut color = move || {
                    for (pixel, discs) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(cells) {
                        // `f32::round` is a library call on plain x86-64.
                        let step = (discs * STEPS_PER_DISC + 0.5) as usize;
                        *pixel = [color[0], color[1], color[2], opacities[step.min(deepest)]];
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
        let Some(placing) = Placing::of(self.columns, self.rows, radius) else {
            return;
        };
        let centers = centers.into_iter().map(|center| (center.into(), ()));
        let bands = Bands::sorted(placing, centers, std::mem::take(&mut self.corners));
        self.add(placing, radius, &bands, |()| 1.0);
        self.corners = bands.stamps;
    }

    /// Adds a disc of `radius` cells for each of `dots`, where `over` is the part of their plane that the grid spans.
    ///
    /// The point `(over.x0, over.y0)` lies at the grid's top left corner and
    /// `(over.x1, over.y1)` at its bottom right one. For a y axis that
    /// points up, `over.y0` is the greater. The result is that of
    /// [`Coverage::add_discs`] for the same centers. This one takes a
    /// fraction of the time when the dots are many, see [`Dots`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{
    ///     kurbo::Rect,
    ///     raster::{Coverage, Dots},
    /// };
    ///
    /// let dots = Dots::new([(15.0, 15.0), (15.0, 15.0), (35.0, 25.0)].map(|point| (point, ())));
    /// let mut coverage = Coverage::new(4, 3);
    /// // Ten units to a cell, with y pointing up.
    /// coverage.add_dots(&dots, Rect::new(0.0, 30.0, 40.0, 0.0), 1.0);
    /// assert_eq!(coverage.cells()[4 + 1], 2.0);
    /// assert_eq!(coverage.cells()[3], 1.0);
    /// ```
    pub fn add_dots(&mut self, dots: &Dots<()>, over: Rect, radius: f64) {
        let Some(placing) = Placing::of(self.columns, self.rows, radius) else {
            return;
        };
        self.add(placing, radius, &Placed::new(dots, placing, over), |()| 1.0);
    }

    /// Adds a disc of `radius` cells for each point of `levels`, each counted as often as its weight says.
    ///
    /// `over` is as in [`Coverage::add_dots`]. Where the points crowd so
    /// that their discs cover a small cell whole, one disc is added for
    /// them with their summed weight, see [`Levels`]. The time this takes
    /// then follows the cells in view and not the number of points.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{
    ///     kurbo::Rect,
    ///     raster::{Coverage, Levels},
    /// };
    ///
    /// let points = [(15.0, 15.0), (15.0, 15.0), (35.0, 25.0)];
    /// let levels = Levels::flat(points.map(|point| (point, 1.0))).leveled();
    /// let mut coverage = Coverage::new(4, 3);
    /// coverage.add_levels(&levels, Rect::new(0.0, 30.0, 40.0, 0.0), 1.0);
    /// assert_eq!(coverage.cells()[4 + 1], 2.0);
    /// assert_eq!(coverage.cells()[3], 1.0);
    /// ```
    pub fn add_levels(&mut self, levels: &Levels<f32>, over: Rect, radius: f64) {
        let Some(placing) = Placing::of(self.columns, self.rows, radius) else {
            return;
        };
        let (points, crowds) = levels.for_discs(self.columns, self.rows, over, radius);
        if let Some((crowds, _)) = crowds {
            let placed = Placed::new(crowds, placing, over);
            self.add(placing, radius, &placed, |weight| weight);
        }
        self.add(
            placing,
            radius,
            &Placed::new(points, placing, over),
            |weight| weight,
        );
    }

    /// Adds the discs of `stamps`, each counted as often as `weight` says for what it carries.
    fn add<T: Copy>(
        &mut self,
        placing: Placing,
        radius: f64,
        stamps: &impl Stamps<T>,
        weight: impl Fn(T) -> f32 + Sync,
    ) {
        let shares = shares(radius, placing.reach);
        let side = placing.side();
        placing.paint(
            stamps,
            &mut self.cells,
            1,
            |cells, stamp_row, column, carried| {
                let weight = weight(carried);
                for (cell, share) in cells.iter_mut().zip(&shares[stamp_row * side + column..]) {
                    *cell += share * weight;
                }
            },
        );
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
            pixels: zeros(4 * columns * rows),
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
        let Some(placing) = Placing::of(self.columns, self.rows, radius) else {
            return;
        };
        let discs = discs
            .into_iter()
            .map(|(center, color)| (center.into(), color));
        self.add(placing, radius, &Bands::sorted(placing, discs, Vec::new()));
    }

    /// Paints a disc of `radius` pixels for each of `dots`, where `over` is the part of their plane that the painting spans.
    ///
    /// The point `(over.x0, over.y0)` lies at the painting's top left corner
    /// and `(over.x1, over.y1)` at its bottom right one. For a y axis that
    /// points up, `over.y0` is the greater. The discs are painted in the
    /// order of [`Dots`], from the least y to the greatest, as
    /// [`Painting::add_discs`] would paint them. This one takes a fraction
    /// of the time when the dots are many.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{
    ///     kurbo::Rect,
    ///     raster::{Dots, Painting},
    /// };
    ///
    /// let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    /// let dots = Dots::new([((5.0, 5.0), red), ((35.0, 5.0), blue)]);
    /// let mut painting = Painting::new(4, 1);
    /// painting.add_dots(&dots, Rect::new(0.0, 10.0, 40.0, 0.0), 0.75);
    /// let pixels = painting.into_pixels();
    /// assert_eq!(pixels[..4], red);
    /// assert_eq!(pixels[12..], blue);
    /// ```
    pub fn add_dots(&mut self, dots: &Dots<[u8; 4]>, over: Rect, radius: f64) {
        let Some(placing) = Placing::of(self.columns, self.rows, radius) else {
            return;
        };
        self.add(placing, radius, &Placed::new(dots, placing, over));
    }

    /// Paints a disc of `radius` pixels for each point of `levels`, in its color.
    ///
    /// `over` and the order are as in [`Painting::add_dots`]. Where the
    /// points crowd so that their discs cover a small cell whole, one disc
    /// is painted for them, in the color that `leveled` merged theirs
    /// into. The time this takes then follows the cells in view and not
    /// the number of points.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::{
    ///     kurbo::Rect,
    ///     raster::{Levels, Painting},
    /// };
    ///
    /// let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    /// let levels = Levels::flat([((5.0, 5.0), red), ((35.0, 5.0), blue)]).leveled(|colors| colors[0]);
    /// let mut painting = Painting::new(4, 1);
    /// painting.add_levels(&levels, Rect::new(0.0, 10.0, 40.0, 0.0), 0.75);
    /// let pixels = painting.into_pixels();
    /// assert_eq!(pixels[..4], red);
    /// assert_eq!(pixels[12..], blue);
    /// ```
    pub fn add_levels(&mut self, levels: &Levels<[u8; 4]>, over: Rect, radius: f64) {
        let Some(placing) = Placing::of(self.columns, self.rows, radius) else {
            return;
        };
        let (points, crowds) = levels.for_discs(self.columns, self.rows, over, radius);
        if let Some((crowds, to_corner)) = crowds {
            // Wider, to close the seams between the discs of neighboring cells.
            let wider = radius.max(to_corner + SEAM);
            if let Some(placing) = Placing::of(self.columns, self.rows, wider) {
                self.add(placing, wider, &Placed::new(crowds, placing, over));
            }
        }
        self.add(placing, radius, &Placed::new(points, placing, over));
    }

    /// Paints the discs of `stamps`.
    fn add(&mut self, placing: Placing, radius: f64, stamps: &impl Stamps<[u8; 4]>) {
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
        // In 256ths, so that a pixel inside the disc takes the color as it is.
        let shares: Vec<u32> = shares(radius, placing.reach)
            .into_iter()
            .map(|share| (share * 256.0) as u32)
            .collect();
        // Per row of each stamp, the cells that lie wholly under the disc. An opaque
        // disc fills them as one run, which costs a fraction of mixing them one by one.
        let side = placing.side();
        let wholly_under = |row: &[u32]| {
            let first = row.iter().position(|share| *share == 256).unwrap_or(side);
            let last = row.iter().rposition(|share| *share == 256);
            (first, last.map_or(first, |last| last + 1))
        };
        let runs: Vec<(usize, usize)> = shares.chunks(side).map(wholly_under).collect();
        let paint = |pixels: &mut [u8], stamp_row: usize, column: usize, color: [u8; 4]| {
            let opacity = (u32::from(color[3]) * 256 + 127) / 255;
            let pixels = pixels.as_chunks_mut::<4>().0;
            let shares = &shares[stamp_row * side + column..][..pixels.len()];
            // Two channels to a number, each with eight bits of room, so two products mix all four.
            const PAIR: u32 = 0x00ff_00ff;
            let above = u32::from_le_bytes([color[0], color[1], color[2], 255]);
            let (above_even, above_odd) = (above & PAIR, (above >> 8) & PAIR);
            let mix_in = |pixels: &mut [[u8; 4]], shares: &[u32]| {
                for (pixel, share) in pixels.iter_mut().zip(shares) {
                    let over = (share * opacity) >> 8;
                    if over == 0 {
                        continue;
                    }
                    let below = u32::from_le_bytes(*pixel);
                    let (below_even, below_odd) = (below & PAIR, (below >> 8) & PAIR);
                    let even = ((above_even * over + below_even * (256 - over)) >> 8) & PAIR;
                    let odd = ((above_odd * over + below_odd * (256 - over)) >> 8) & PAIR;
                    *pixel = (even | odd << 8).to_le_bytes();
                }
            };
            if opacity < 256 {
                mix_in(pixels, shares);
                return;
            }
            let run = runs[stamp_row];
            let within = |in_stamp: usize| in_stamp.saturating_sub(column).min(pixels.len());
            let (first, last) = (within(run.0), within(run.1));
            mix_in(&mut pixels[..first], &shares[..first]);
            pixels[first..last].fill([color[0], color[1], color[2], 255]);
            mix_in(&mut pixels[last..], &shares[last..]);
        };
        placing.paint(stamps, &mut self.pixels, 4, paint);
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
        let per_thread = pixels_per_thread(scaled.len() / 4);
        let alone = 4 * per_thread >= scaled.len();
        thread::scope(|scope| {
            for pixels in scaled.chunks_mut(4 * per_thread) {
                let mut whole_colors = move || {
                    for pixel in pixels.as_chunks_mut::<4>().0 {
                        let opacity = u32::from(pixel[3]);
                        if opacity > 0 && opacity < 255 {
                            let whole = |scaled: u8| {
                                ((u32::from(scaled) * 255 + opacity / 2) / opacity).min(255) as u8
                            };
                            *pixel = [whole(pixel[0]), whole(pixel[1]), whole(pixel[2]), pixel[3]];
                        }
                    }
                };
                if alone {
                    whole_colors();
                } else {
                    scope.spawn(whole_colors);
                }
            }
        });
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

/// The colors of a range of numbers, sampled into a table.
///
/// A color is four bytes, as in [`Painting`].
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::raster::Ramp;
///
/// let ramp = Ramp::new((0.0, 10.0), [[0, 0, 0, 255], [100, 100, 100, 255], [200, 200, 200, 255]]);
/// assert_eq!(ramp.color(5.0), [100, 100, 100, 255]);
/// assert_eq!(ramp.color(99.0), [200, 200, 200, 255]);
/// assert_eq!(ramp.color(f32::NAN), [0, 0, 0, 0]);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Ramp {
    low: f32,
    /// The number of colors past the first per unit of value.
    steps_per_unit: f32,
    colors: Vec<[u8; 4]>,
}

impl Ramp {
    /// Returns a ramp that spreads `colors` evenly from the first number of `domain` to the second.
    ///
    /// A ramp sampled at 256 colors is as smooth as a screen shows. Without
    /// colors every number is clear.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Ramp;
    ///
    /// let grays = (0..=255).map(|shade| [shade, shade, shade, 255]);
    /// let ramp = Ramp::new((-1.0, 1.0), grays);
    /// assert_eq!(ramp.color(-1.0), [0, 0, 0, 255]);
    /// assert_eq!(ramp.color(1.0), [255, 255, 255, 255]);
    /// ```
    pub fn new(domain: (f32, f32), colors: impl IntoIterator<Item = [u8; 4]>) -> Self {
        let colors: Vec<[u8; 4]> = colors.into_iter().collect();
        let span = domain.1 - domain.0;
        let steps = colors.len().saturating_sub(1) as f32;
        Self {
            low: domain.0,
            steps_per_unit: if span == 0.0 { 0.0 } else { steps / span },
            colors,
        }
    }

    /// Returns the color of `value`: that of the nearer end outside the domain, and clear for NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Ramp;
    ///
    /// let ramp = Ramp::new((0.0, 1.0), [[9, 9, 9, 255], [200, 0, 0, 255]]);
    /// assert_eq!(ramp.color(0.2), [9, 9, 9, 255]);
    /// assert_eq!(ramp.color(0.8), [200, 0, 0, 255]);
    /// assert_eq!(ramp.color(-4.0), [9, 9, 9, 255]);
    /// ```
    pub fn color(&self, value: f32) -> [u8; 4] {
        if value.is_nan() || self.colors.is_empty() {
            return [0; 4];
        }
        let step = ((value - self.low) * self.steps_per_unit + 0.5).max(0.0) as usize;
        self.colors[step.min(self.colors.len() - 1)]
    }
}

/// How the numbers of several cells become the number of one pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Aggregate {
    /// Their mean. A lone high cell among low ones fades at a distance.
    #[default]
    Mean,
    /// The greatest. A lone high cell stays visible however far the view is.
    Max,
    /// The least.
    Min,
}

impl Aggregate {
    /// Returns the number that stands for `values`. NaN values are left out, and no values give NaN.
    fn of(self, values: impl Iterator<Item = f32>) -> f32 {
        let known = values.filter(|value| !value.is_nan());
        match self {
            Self::Mean => {
                let (sum, count) = known.fold((0.0f64, 0u32), |(sum, count), value| {
                    (sum + f64::from(value), count + 1)
                });
                if count == 0 {
                    f32::NAN
                } else {
                    (sum / f64::from(count)) as f32
                }
            }
            Self::Max => known.fold(f32::NAN, f32::max),
            Self::Min => known.fold(f32::NAN, f32::min),
        }
    }
}

/// A grid of numbers, such as a heatmap, kept ready to become pixels at any zoom.
///
/// A chart with millions of cells cannot draw a rectangle each. It makes a
/// `Cells` once and paints it anew, at the size of the plot, whenever the
/// view changes. Under the grid lie coarser copies of it, each half as
/// large along its longer side or along both, so a view from afar reads
/// about one number per pixel and not every cell. A clone shares the numbers.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::raster::{Cells, Ramp};
/// use kurbo::Rect;
///
/// let grays = Ramp::new((0.0, 255.0), (0..=255).map(|shade| [shade, shade, shade, 255]));
/// let cells = Cells::new(2, [0.0, 255.0, 255.0, 0.0]);
/// assert_eq!((cells.columns(), cells.rows()), (2, 2));
/// let pixels = cells.painted(4, 4, Rect::new(0.0, 0.0, 4.0, 4.0), &grays).into_pixels();
/// let (dark, light) = ([0, 0, 0, 255], [255, 255, 255, 255]);
/// assert_eq!(pixels[..16], [dark, dark, light, light].concat());
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Cells {
    aggregate: Aggregate,
    /// The grid itself, then each coarser copy made from the one before.
    levels: Vec<Level>,
}

/// A grid of numbers in which each stands for `across` by `down` cells of the finest grid.
#[derive(Clone, Debug, PartialEq)]
struct Level {
    columns: usize,
    rows: usize,
    across: usize,
    down: usize,
    /// Row by row, the top row first.
    values: Arc<Vec<f32>>,
}

impl Level {
    /// Returns the copy half as large along the longer side, or along both when the sides are alike.
    fn halved(&self, aggregate: Aggregate) -> Self {
        let (wide, tall) = (self.columns >= 2 * self.rows, self.rows >= 2 * self.columns);
        let (by_x, by_y) = (if tall { 1 } else { 2 }, if wide { 1 } else { 2 });
        let (columns, rows) = (self.columns.div_ceil(by_x), self.rows.div_ceil(by_y));
        let mut values = vec![0.0; columns * rows];
        let rows_per_thread = (pixels_per_thread(columns * rows) / columns.max(1)).max(1);
        thread::scope(|scope| {
            let bands = values.chunks_mut((columns * rows_per_thread).max(1));
            for (band, into) in bands.enumerate() {
                let mut fill = move || {
                    for (line, row) in into
                        .chunks_mut(columns.max(1))
                        .zip(band * rows_per_thread..)
                    {
                        let from_rows = by_y * row..(by_y * row + by_y).min(self.rows);
                        for (column, value) in line.iter_mut().enumerate() {
                            let from_columns =
                                by_x * column..(by_x * column + by_x).min(self.columns);
                            *value = self.aggregated(aggregate, from_columns, from_rows.clone());
                        }
                    }
                };
                if rows_per_thread >= rows {
                    fill();
                } else {
                    scope.spawn(fill);
                }
            }
        });
        Self {
            columns,
            rows,
            across: self.across * by_x,
            down: self.down * by_y,
            values: Arc::new(values),
        }
    }

    /// Returns the number that stands for the cells in `columns` and `rows`, or NaN for none.
    fn aggregated(&self, aggregate: Aggregate, columns: Range<usize>, rows: Range<usize>) -> f32 {
        if columns.len() == 1 && rows.len() == 1 {
            return self.values[rows.start * self.columns + columns.start];
        }
        let cells = rows.flat_map(|row| {
            let start = row * self.columns;
            self.values[start + columns.start..start + columns.end]
                .iter()
                .copied()
        });
        aggregate.of(cells)
    }
}

impl Cells {
    /// Returns a grid of `columns` cells per row, filled row by row from `values`, the top row first.
    ///
    /// Values past the last full row are left out. Zero columns give an
    /// empty grid. A NaN is a missing cell, which is painted clear. Cells
    /// that share a pixel show their mean, see [`Cells::aggregated`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    ///
    /// let cells = Cells::new(2, [1.0, 2.0, 3.0, 4.0, 5.0]);
    /// assert_eq!((cells.columns(), cells.rows()), (2, 2));
    /// assert_eq!(cells.value(1, 1), 4.0);
    /// ```
    pub fn new(columns: usize, values: impl IntoIterator<Item = f32>) -> Self {
        let mut values: Vec<f32> = values.into_iter().collect();
        let rows = values.len().checked_div(columns).unwrap_or(0);
        values.truncate(columns * rows);
        let finest = Level {
            columns,
            rows,
            across: 1,
            down: 1,
            values: Arc::new(values),
        };
        Self::over(finest, Aggregate::Mean)
    }

    /// Returns the grid with the cells of a pixel standing as `aggregate` says.
    ///
    /// The coarser copies are made again, which reads every cell once.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::{Aggregate, Cells, Ramp};
    /// use kurbo::Rect;
    ///
    /// let grays = Ramp::new((0.0, 255.0), (0..=255).map(|shade| [shade, shade, shade, 255]));
    /// let one_pixel = Rect::new(0.0, 0.0, 1.0, 1.0);
    /// let cells = Cells::new(2, [0.0, 0.0, 0.0, 200.0]);
    /// assert_eq!(cells.painted(1, 1, one_pixel, &grays).into_pixels()[0], 50);
    /// let highest = cells.aggregated(Aggregate::Max);
    /// assert_eq!(highest.painted(1, 1, one_pixel, &grays).into_pixels()[0], 200);
    /// ```
    pub fn aggregated(mut self, aggregate: Aggregate) -> Self {
        Self::over(self.levels.swap_remove(0), aggregate)
    }

    /// Returns the grid `finest` with its coarser copies.
    fn over(finest: Level, aggregate: Aggregate) -> Self {
        let mut levels = vec![finest];
        while let Some(last) = levels
            .last()
            .filter(|last| last.columns.max(last.rows) > SMALLEST_LEVEL)
        {
            let coarser = last.halved(aggregate);
            levels.push(coarser);
        }
        Self { aggregate, levels }
    }

    /// Returns the number of columns.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    ///
    /// assert_eq!(Cells::new(4, [0.0; 12]).columns(), 4);
    /// ```
    pub fn columns(&self) -> usize {
        self.levels[0].columns
    }

    /// Returns the number of rows.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    ///
    /// assert_eq!(Cells::new(4, [0.0; 12]).rows(), 3);
    /// ```
    pub fn rows(&self) -> usize {
        self.levels[0].rows
    }

    /// Returns the number in the cell at `column` and `row`, counted from the top left.
    ///
    /// # Panics
    ///
    /// Panics if the cell is outside the grid.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Cells;
    ///
    /// let cells = Cells::new(3, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    /// assert_eq!(cells.value(2, 0), 3.0);
    /// assert_eq!(cells.value(0, 1), 4.0);
    /// ```
    pub fn value(&self, column: usize, row: usize) -> f32 {
        assert!(
            column < self.columns(),
            "column {column} of {}",
            self.columns()
        );
        self.levels[0].values[row * self.columns() + column]
    }

    /// Returns `columns` by `rows` pixels that show the grid stretched over `over`, colored by `ramp`.
    ///
    /// `over` is in pixels of the result, and the top row of cells is at its
    /// top. A pixel that several cells share shows their mean, or what
    /// [`Cells::aggregated`] chose, so small cells blend and large ones keep
    /// a sharp edge. A pixel outside `over` is clear. The time taken follows
    /// the number of pixels, however many cells there are.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::{Cells, Ramp};
    /// use kurbo::Rect;
    ///
    /// let grays = Ramp::new((0.0, 255.0), (0..=255).map(|shade| [shade, shade, shade, 255]));
    /// let cells = Cells::new(2, [0.0, 255.0]);
    /// let small = cells.painted(1, 1, Rect::new(0.0, 0.0, 1.0, 1.0), &grays).into_pixels();
    /// assert_eq!(small, [128, 128, 128, 255]);
    /// let aside = cells.painted(4, 1, Rect::new(2.0, 0.0, 4.0, 1.0), &grays).into_pixels();
    /// assert_eq!(aside[..8], [0; 8]);
    /// ```
    pub fn painted(&self, columns: usize, rows: usize, over: Rect, ramp: &Ramp) -> Painting {
        let over = over.abs();
        // The coarsest copy whose cells are no larger than a pixel on either axis.
        let cells_per_pixel = |cells: usize, length: f64| (cells as f64 / length).max(1.0);
        let (across, down) = (
            cells_per_pixel(self.columns(), over.width()),
            cells_per_pixel(self.rows(), over.height()),
        );
        let fits = |level: &&Level| level.across as f64 <= across && level.down as f64 <= down;
        let level = self.levels.iter().rfind(fits).unwrap_or(&self.levels[0]);
        // A coarser copy's last cells may reach past the grid, by less than one of them.
        let reach = |count: usize, per: usize, of: usize| (count * per) as f64 / of.max(1) as f64;
        let touched_across = touched(
            columns,
            over.x0,
            over.width() * reach(level.columns, level.across, self.columns()),
            level.columns,
        );
        let touched_down = touched(
            rows,
            over.y0,
            over.height() * reach(level.rows, level.down, self.rows()),
            level.rows,
        );
        let mut pixels = vec![0; 4 * columns * rows];
        let rows_per_thread = (pixels_per_thread(columns * rows) / columns.max(1)).max(1);
        let bands = pixels.chunks_mut((4 * columns * rows_per_thread).max(1));
        thread::scope(|scope| {
            let across = &touched_across;
            for (band, down) in bands.zip(touched_down.chunks(rows_per_thread)) {
                let mut color = move || {
                    let lines = band.chunks_mut((4 * columns).max(1));
                    for (line, cell_rows) in lines.zip(down) {
                        let line = line.as_chunks_mut::<4>().0.iter_mut();
                        for (pixel, cell_columns) in line.zip(across) {
                            let (cell_columns, cell_rows) =
                                (cell_columns.clone(), cell_rows.clone());
                            let value = level.aggregated(self.aggregate, cell_columns, cell_rows);
                            *pixel = ramp.color(value);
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

/// Returns `items` in ascending order, sorted on several threads when they are many.
///
/// Each thread sorts a run, and neighboring runs are merged until one is
/// left. Sorting 20,000,000 points on one thread took the whole 2.2 s that a
/// page waited for its first picture.
fn sorted_on_threads<T: Copy + Ord + Send + Sync>(mut items: Vec<T>) -> Vec<T> {
    let mut run = items.len().div_ceil(threads()).max(DISCS_PER_THREAD);
    if run >= items.len() {
        items.sort_unstable();
        return items;
    }
    thread::scope(|scope| {
        for part in items.chunks_mut(run) {
            scope.spawn(|| part.sort_unstable());
        }
    });
    let mut merged = items.clone();
    while run < items.len() {
        thread::scope(|scope| {
            for (pair, into) in items.chunks(2 * run).zip(merged.chunks_mut(2 * run)) {
                scope.spawn(move || {
                    let (mut first, mut second) = pair.split_at(run.min(pair.len()));
                    for slot in into {
                        let from_first = match (first.first(), second.first()) {
                            (Some(one), Some(other)) => one <= other,
                            (one, _) => one.is_some(),
                        };
                        let taken = if from_first { &mut first } else { &mut second };
                        *slot = taken[0];
                        *taken = &taken[1..];
                    }
                });
            }
        });
        std::mem::swap(&mut items, &mut merged);
        run *= 2;
    }
    items
}

/// Returns `length` zeros, written by several threads when they are many.
///
/// Fresh memory costs a page fault per page at its first write, about 12 ms
/// for the pixels of a large window on one thread. The discs of a zoomed-in
/// view are few and paint on one thread, so the faults are taken here.
fn zeros<T: Copy + Default + Send>(length: usize) -> Vec<T> {
    let mut zeros = vec![T::default(); length];
    if pixels_per_thread(length) < length {
        clear(&mut zeros);
    }
    zeros
}

/// Sets every value to zero, on several threads when they are many.
fn clear<T: Copy + Default + Send>(values: &mut [T]) {
    let per_thread = pixels_per_thread(values.len());
    if per_thread >= values.len() {
        values.fill(T::default());
        return;
    }
    thread::scope(|scope| {
        for part in values.chunks_mut(per_thread) {
            scope.spawn(|| part.fill(T::default()));
        }
    });
}

/// Returns how many of `pixels` pixels each thread colors: all of them when they are few.
fn pixels_per_thread(pixels: usize) -> usize {
    if pixels < 2 * PIXELS_PER_THREAD {
        pixels.max(1)
    } else {
        pixels.div_ceil(threads())
    }
}

/// Returns how many threads a large grid is painted on.
fn threads() -> usize {
    let cores = thread::available_parallelism().map_or(1, NonZero::get);
    cores.saturating_sub(SPARE_CORES).clamp(1, MOST_THREADS)
}

/// Discs to paint, as stamps, with the bands of rows that threads paint apart.
///
/// A stamp is the square of cells about a disc. It is kept as its top left
/// cell and what the disc carries, such as a color.
trait Stamps<T>: Sync {
    /// Returns the first row of each band, then the number of rows.
    ///
    /// Discs gather in a few rows when the data is clustered, so a band is
    /// cut where it holds its share of the discs, not its share of the rows.
    fn edges(&self) -> &[usize];

    /// Returns the stamps to paint in the rows from `first` up to `last`, in the order of their discs.
    ///
    /// It may return stamps that touch none of these rows.
    fn between(&self, first: usize, last: usize) -> impl Iterator<Item = Stamp<T>>;
}

/// Where the stamps of discs fall in a grid.
#[derive(Clone, Copy)]
struct Placing {
    columns: usize,
    rows: usize,
    /// How many cells a stamp reaches to each side of its center's cell.
    reach: isize,
}

impl Placing {
    /// Returns the placing of discs of `radius` cells, or `None` when such discs paint nothing.
    fn of(columns: usize, rows: usize, radius: f64) -> Option<Self> {
        let paints = radius > 0.0 && radius.is_finite() && columns * rows > 0;
        paints.then(|| Self {
            columns,
            rows,
            reach: radius.ceil() as isize,
        })
    }

    /// Returns the number of cells along a side of a stamp.
    fn side(self) -> usize {
        (2 * self.reach + 1) as usize
    }

    /// Returns the left and top cells of the stamp of a disc and the place of its center in its cell.
    ///
    /// The center moves to the nearest quarter of a cell. Returns `None` for
    /// a disc that cannot touch the grid, or whose center is not finite.
    fn stamp(self, center: Point) -> Option<(i32, i32, u8)> {
        let reach = self.reach;
        // Moved by the reach, a center that can touch the grid is not negative,
        // so cutting off a fraction is the floor. `f64::floor` is a call on x86-64.
        let (moved, span) = (reach as f64, (2 * reach) as f64);
        let steps = STEPS_PER_CELL as f64;
        let (across, down) = (self.columns as f64 + span, self.rows as f64 + span);
        let (x, y) = (center.x + moved, center.y + moved);
        if !(x >= 0.0 && x < across && y >= 0.0 && y < down) {
            return None;
        }
        // The center, to the nearest step of a cell: the cell and the step inside it.
        let (x, y) = ((x * steps + 0.5) as isize, (y * steps + 0.5) as isize);
        let step = (y % STEPS_PER_CELL) * STEPS_PER_CELL + x % STEPS_PER_CELL;
        let (left, top) = (
            x / STEPS_PER_CELL - 2 * reach,
            y / STEPS_PER_CELL - 2 * reach,
        );
        Some((left as i32, top as i32, step as u8))
    }

    /// Returns band edges for discs that are `discs` many, where `row_of` gives the row of the disc at a rank.
    ///
    /// Without enough discs for more than one thread, the grid is one band.
    fn edges(self, discs: usize, row_of: impl Fn(usize) -> usize) -> Vec<usize> {
        let bands = if discs < DISCS_PER_THREAD {
            1
        } else {
            threads()
        };
        let mut edges: Vec<usize> = (1..bands)
            .map(|band| row_of(discs * band / bands).min(self.rows))
            .collect();
        edges.extend([0, self.rows]);
        edges.sort_unstable();
        edges.dedup();
        edges
    }

    /// Calls `paint` for each row of each stamp that lies in the grid.
    ///
    /// `cells` holds the grid row by row, `per_cell` values for each cell.
    /// `paint` gets the values of the cells the row covers, the row's number
    /// among the rows of what [`shares`] returns, the column of the stamp
    /// that the first cell lies in, and what the disc carries. Each band has
    /// a thread, which paints the rows in its band.
    fn paint<C: Send, T: Copy>(
        self,
        stamps: &impl Stamps<T>,
        mut cells: &mut [C],
        per_cell: usize,
        paint: impl Fn(&mut [C], usize, usize, T) + Sync,
    ) {
        let (columns, side) = (self.columns as isize, self.side() as isize);
        let row_length = per_cell * self.columns;
        let edges = stamps.edges();
        thread::scope(|scope| {
            let paint = &paint;
            for rows in edges.windows(2) {
                let (band, below) =
                    std::mem::take(&mut cells).split_at_mut((rows[1] - rows[0]) * row_length);
                cells = below;
                let (first_row, last_row) = (rows[0] as isize, rows[1] as isize);
                let mut paint_band = move || {
                    for (left, top, step, carried) in stamps.between(rows[0], rows[1]) {
                        let (left, top) = (left as isize, top as isize);
                        let (first, last) = (left.max(0), (left + side).min(columns));
                        for row in top.max(first_row)..(top + side).min(last_row) {
                            let start = (row - first_row) as usize * row_length;
                            let covered = per_cell * first as usize..per_cell * last as usize;
                            let stamp_row = step as usize * side as usize + (row - top) as usize;
                            let column = (first - left) as usize;
                            paint(&mut band[start..][covered], stamp_row, column, carried);
                        }
                    }
                };
                if edges.len() == 2 {
                    paint_band();
                } else {
                    scope.spawn(paint_band);
                }
            }
        });
    }
}

/// The stamps of discs that came in any order, kept as a list. Each band's thread reads all of it.
struct Bands<T> {
    /// In the order the discs came.
    stamps: Vec<Stamp<T>>,
    edges: Vec<usize>,
}

impl<T> Bands<T> {
    /// Collects the stamps of `discs`. `stamps` is reused for its memory.
    fn sorted(
        placing: Placing,
        discs: impl Iterator<Item = (Point, T)>,
        mut stamps: Vec<Stamp<T>>,
    ) -> Self {
        stamps.clear();
        stamps.reserve(discs.size_hint().0);
        let mut discs_in_row = vec![0usize; placing.rows];
        for (center, carried) in discs {
            if let Some((left, top, step)) = placing.stamp(center) {
                let middle = top as isize + placing.reach;
                discs_in_row[middle.clamp(0, placing.rows as isize - 1) as usize] += 1;
                stamps.push((left, top, step, carried));
            }
        }
        // The row below which a given number of discs lie.
        let mut discs_above = discs_in_row;
        let mut total = 0;
        for in_row in &mut discs_above {
            total += *in_row;
            *in_row = total;
        }
        let row_of = |rank: usize| discs_above.partition_point(|above| *above <= rank);
        let edges = placing.edges(stamps.len(), row_of);
        Self { stamps, edges }
    }
}

impl<T: Copy + Sync> Stamps<T> for Bands<T> {
    fn edges(&self) -> &[usize] {
        &self.edges
    }

    fn between(&self, _: usize, _: usize) -> impl Iterator<Item = Stamp<T>> {
        self.stamps.iter().copied()
    }
}

/// Points sorted by y, each with what its dot carries, such as a color.
///
/// A chart with a million dots paints them again for each view. Painting
/// takes threads, and each thread needs the dots of its own rows. A view
/// keeps the order of the y values, so sorted points give each thread its
/// dots as one run, found by a search. Dots in any order would have to be
/// sorted into rows for every view.
///
/// [`Coverage::add_dots`] and [`Painting::add_dots`] paint them. A point
/// that is not finite is left out.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::raster::Dots;
///
/// let dots = Dots::new([((1.0, 9.0), 'a'), ((2.0, 3.0), 'b'), ((f64::NAN, 0.0), 'c')]);
/// assert_eq!(dots.len(), 2);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Dots<T> {
    xs: Vec<f64>,
    /// Ascending.
    ys: Vec<f64>,
    carried: Vec<T>,
}

impl<T> Dots<T> {
    /// Returns the dots at `points`, sorted by y. Points with the same y keep their order.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Dots;
    ///
    /// let plain = Dots::new([(4.0, 2.0), (1.0, 5.0)].map(|point| (point, ())));
    /// assert_eq!(plain.len(), 2);
    /// ```
    pub fn new(points: impl IntoIterator<Item = (impl Into<Point>, T)>) -> Self
    where
        T: Copy + Send + Sync,
    {
        let dots: Vec<(Point, T)> = points
            .into_iter()
            .map(|(point, carried)| (point.into(), carried))
            .filter(|(point, _)| point.is_finite())
            .collect();
        // A whole number in the order of `f64::total_cmp`, with the point's place to break ties.
        let key = |(place, (point, _)): (usize, &(Point, T))| {
            let bits = point.y.to_bits() as i64;
            (bits ^ (((bits >> 63) as u64) >> 1) as i64, place)
        };
        let order = sorted_on_threads(dots.iter().enumerate().map(key).collect());
        let (mut xs, mut ys) = (vec![0.0; dots.len()], vec![0.0; dots.len()]);
        let mut carried: Vec<T> = dots
            .first()
            .map_or(Vec::new(), |dot| vec![dot.1; dots.len()]);
        // Each dot is read from where it came, which is all over memory, so threads share the work.
        let per_thread = dots.len().div_ceil(threads()).max(DISCS_PER_THREAD);
        let dots = &dots;
        thread::scope(|scope| {
            let parts = xs.chunks_mut(per_thread).zip(ys.chunks_mut(per_thread));
            let parts = parts.zip(carried.chunks_mut(per_thread));
            for (((xs, ys), carried), order) in parts.zip(order.chunks(per_thread)) {
                let mut fill = move || {
                    for (slot, (_, place)) in order.iter().enumerate() {
                        let (point, with) = dots[*place];
                        (xs[slot], ys[slot], carried[slot]) = (point.x, point.y, with);
                    }
                };
                if per_thread >= dots.len() {
                    fill();
                } else {
                    scope.spawn(fill);
                }
            }
        });
        Self { xs, ys, carried }
    }

    /// Returns the number of dots.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Dots;
    ///
    /// assert_eq!(Dots::new([((0.0, 0.0), ())]).len(), 1);
    /// ```
    pub fn len(&self) -> usize {
        self.ys.len()
    }

    /// Returns whether there is no dot.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Dots;
    ///
    /// assert!(Dots::new([((f64::INFINITY, 0.0), ())]).is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.ys.is_empty()
    }
}

impl<T: Copy + Send + Sync> Dots<T> {
    /// Returns the dots that `keep` holds, in their order, each with what `carried` makes of what it carried.
    fn kept<U: Send>(
        &self,
        keep: &(impl Fn(Point) -> bool + Sync),
        carried: &(impl Fn(T) -> U + Sync),
    ) -> Dots<U> {
        let per_thread = self.len().div_ceil(threads()).max(DISCS_PER_THREAD);
        let part = |from: usize| {
            let to = (from + per_thread).min(self.len());
            let (mut xs, mut ys, mut with) = (Vec::new(), Vec::new(), Vec::new());
            for index in from..to {
                if keep(Point::new(self.xs[index], self.ys[index])) {
                    xs.push(self.xs[index]);
                    ys.push(self.ys[index]);
                    with.push(carried(self.carried[index]));
                }
            }
            (xs, ys, with)
        };
        let part = &part;
        let parts: Vec<_> = thread::scope(|scope| {
            let starts = (0..self.len()).step_by(per_thread);
            let parts: Vec<_> = starts.map(|from| scope.spawn(move || part(from))).collect();
            let parts = parts.into_iter().map(|part| part.join());
            parts
                .map(|part| part.expect("the caller's closures do not panic"))
                .collect()
        });
        let mut kept = Dots {
            xs: Vec::new(),
            ys: Vec::new(),
            carried: Vec::new(),
        };
        for (xs, ys, with) in parts {
            kept.xs.extend(xs);
            kept.ys.extend(ys);
            kept.carried.extend(with);
        }
        kept
    }
}

/// Points with coarser stand-ins for the views in which they crowd.
///
/// Twenty million dots take too long to paint one by one, and most of them
/// change nothing: where dots cover a spot many times over, a few would
/// show the same. A level lays a grid of cells over the points. A crowded
/// cell gets one dot for its points. In every other cell only points that
/// lie closer together than a quarter of a dot's radius share a dot, so the
/// dots that stand alone and the thin fringe of a cloud stay as they are. `leveled` makes the levels. What counts as crowded differs
/// between dots that add up and dots that cover each other, so there is one
/// `leveled` for weights and one for colors.
///
/// [`Coverage::add_levels`] and [`Painting::add_levels`] take the coarsest
/// level whose cells a disc of the given radius covers from middle to
/// corner. Zoomed in far enough, no level fits and every point is painted.
/// Fewer than about two million points get no levels.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::raster::Levels;
///
/// let points = [(1.0, 9.0), (2.0, 3.0)];
/// let counted = Levels::flat(points.map(|point| (point, 1.0f32))).leveled();
/// assert_eq!(counted.len(), 2);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Levels<T> {
    all: Dots<T>,
    /// The coarsest first.
    levels: Vec<Thinned<T>>,
}

#[derive(Clone, Debug, PartialEq)]
struct Thinned<T> {
    /// The width and height of a cell, in the units of the points.
    cell: (f64, f64),
    /// The points of the cells that keep theirs.
    points: Dots<T>,
    /// One dot for each other cell.
    crowds: Dots<T>,
}

impl<T: Copy + Send + Sync> Levels<T> {
    /// Returns the points without levels, which takes a fraction of the time the levels take.
    ///
    /// A chart can show its first picture from these and make the levels
    /// with `leveled` on another thread meanwhile. Painted, they are the
    /// dots of [`Dots`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Levels;
    ///
    /// let flat = Levels::flat([((4.0, 2.0), 1.0f32), ((1.0, 5.0), 1.0)]);
    /// let leveled = flat.clone().leveled();
    /// assert_eq!(leveled.len(), flat.len());
    /// ```
    pub fn flat(points: impl IntoIterator<Item = (impl Into<Point>, T)>) -> Self {
        Self {
            all: Dots::new(points),
            levels: Vec::new(),
        }
    }

    /// Returns the points that `keep` holds, with their levels, each carrying what `carried` makes of what it carried.
    ///
    /// A selection is such a part: the points inside a lasso, in the color
    /// of a selected dot. The levels are those of all the points with the
    /// dots outside left out, so nothing is sorted and no level is made
    /// again. A dot that stands for a crowd is kept by its own place, which
    /// is off by less than a dot where the level is painted. The points
    /// are tested on several threads.
    ///
    /// # Panics
    ///
    /// Panics if `keep` or `carried` panics.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Levels;
    ///
    /// let points = [(1.0, 9.0), (2.0, 3.0), (6.0, 4.0)];
    /// let counted = Levels::flat(points.map(|point| (point, 1.0f32)));
    /// let left = counted.kept(|point| point.x < 5.0, |_| [0, 0, 255, 255]);
    /// assert_eq!(left.len(), 2);
    /// ```
    pub fn kept<U: Copy + Send + Sync>(
        &self,
        keep: impl Fn(Point) -> bool + Sync,
        carried: impl Fn(T) -> U + Sync,
    ) -> Levels<U> {
        let part = |dots: &Dots<T>| dots.kept(&keep, &carried);
        let level = |level: &Thinned<T>| Thinned {
            cell: level.cell,
            points: part(&level.points),
            crowds: part(&level.crowds),
        };
        Levels {
            all: part(&self.all),
            levels: self.levels.iter().map(level).collect(),
        }
    }

    fn leveled_from(
        mut self,
        least: usize,
        crowds: Crowds,
        merged: impl Fn(&[T]) -> T + Sync,
    ) -> Self {
        if self.all.len() >= least.max(1) {
            let all = &self.all;
            let places = all.xs.iter().zip(&all.ys).zip(&all.carried);
            let points: Vec<(Point, T)> = places
                .map(|((x, y), carried)| (Point::new(*x, *y), *carried))
                .collect();
            self.levels = Self::levels_of(&points, crowds, &merged);
        }
        self
    }

    #[cfg(test)]
    fn of_at_least(
        least: usize,
        points: impl IntoIterator<Item = (impl Into<Point>, T)>,
        crowds: Crowds,
        merged: impl Fn(&[T]) -> T + Sync,
    ) -> Self {
        Self::flat(points).leveled_from(least, crowds, merged)
    }

    fn levels_of(
        points: &[(Point, T)],
        crowds_are: Crowds,
        merged: &(impl Fn(&[T]) -> T + Sync),
    ) -> Vec<Thinned<T>> {
        let extent = points.iter().fold(
            Rect::from_points(points[0].0, points[0].0),
            |extent, (point, _)| extent.union_pt(*point),
        );
        let fits = u32::try_from(points.len()).is_ok();
        if !(extent.width() > 0.0 && extent.height() > 0.0 && fits) {
            return Vec::new();
        }
        // The cell of the finest grid that a point lies in, with the bits of its column and
        // row in turn. Sorted by that, the points of a cell of any coarser grid lie in one run.
        let finest = f64::from(1u32 << FINEST_GRID);
        let along = |value: f64, start: f64, length: f64| {
            (((value - start) / length * finest) as u32).min((1 << FINEST_GRID) - 1)
        };
        let cell_of = |point: Point| {
            let column = along(point.x, extent.x0, extent.width());
            let row = along(point.y, extent.y0, extent.height());
            (spread(row) | spread(column) << 1) as u32
        };
        let by_cell: Vec<(u32, u32)> = points
            .iter()
            .enumerate()
            .map(|(index, (point, _))| (cell_of(*point), index as u32))
            .collect();
        let by_cell = &sorted_on_threads(by_cell);

        // A level drops `shift` bits of the sorted cells. Each bit halves the grid along one
        // side, the rows first, so every other level has cells twice as high as the grid's.
        // A plot is mostly wider than high, which makes the cells of a square grid wide.
        let level = |shift: u32| {
            let (columns, rows) = (FINEST_GRID - shift / 2, FINEST_GRID - shift.div_ceil(2));
            let cell = (
                extent.width() / f64::from(1u32 << columns),
                extent.height() / f64::from(1u32 << rows),
            );
            // After an odd number of dropped bits, the lowest bit left is a column's.
            let column_and_row = |cell: u32| {
                let (even, odd) = (gathered(cell), gathered(cell >> 1));
                if shift.is_multiple_of(2) {
                    (odd, even)
                } else {
                    (even, odd)
                }
            };
            let cell_of = |entry: &(u32, u32)| (entry.0 >> shift) as usize;
            let runs = || by_cell.chunk_by(|first, second| cell_of(first) == cell_of(second));
            // How many points each cell holds, in the order of the sorted cells. A count
            // stops at 255, which is more than the nine cells of a crowd need together.
            let mut held = vec![0u8; 1 << (2 * FINEST_GRID - shift)];
            for run in runs() {
                held[cell_of(&run[0])] = run.len().min(255) as u8;
            }
            let crowded = |cell: usize| {
                let (column, row) = column_and_row(cell as u32);
                let beside = |(across, down): (i64, i64)| {
                    let (column, row) = (i64::from(column) + across, i64::from(row) + down);
                    let inside =
                        (0..1i64 << columns).contains(&column) && (0..1i64 << rows).contains(&row);
                    let (column, row) = (spread(column as u32), spread(row as u32));
                    let cell = if shift.is_multiple_of(2) {
                        row | column << 1
                    } else {
                        column | row << 1
                    };
                    if inside { held[cell as usize] } else { 0 }
                };
                let mut counts = (-1..=1)
                    .flat_map(|down| (-1..=1).map(move |across| (across, down)))
                    .map(beside);
                match crowds_are {
                    // A cell beside an empty one keeps its points, so that the edge of a
                    // dense part stays as crisp as its points make it.
                    Crowds::Added => {
                        usize::from(held[cell]) >= CROWD && counts.all(|count| count > 0)
                    }
                    // A cell counts for twice its share at most. Many points at one place,
                    // as in whole-number data, do not make the cells around them a crowd.
                    Crowds::Covering => {
                        let capped = counts.map(|count| usize::from(count).min(2 * CROWD));
                        capped.sum::<usize>() >= 9 * CROWD
                    }
                }
            };
            let most = points.len() / 4 * 3;
            let mut kept: Vec<(Point, T)> = Vec::new();
            let mut crowds: Vec<(Point, T)> = Vec::new();
            let (mut crowd, mut carried): (Vec<(Point, T)>, Vec<T>) = Default::default();
            for run in runs() {
                // A level that keeps most of the points saves too little for its memory.
                if kept.len() + crowds.len() > most {
                    return None;
                }
                let cell_key = cell_of(&run[0]);
                // Returns the mean place of the points of a run and what `merged` makes of
                // what they carry, taken in the order in which they are painted.
                let mut one_dot_for = |run: &[(u32, u32)]| {
                    crowd.clear();
                    crowd.extend(run.iter().map(|(_, index)| points[*index as usize]));
                    crowd.sort_by(|(first, _), (second, _)| first.y.total_cmp(&second.y));
                    carried.clear();
                    carried.extend(crowd.iter().map(|(_, carried)| *carried));
                    let places = crowd.iter().map(|(place, _)| place.to_vec2());
                    let sum = places.fold(Vec2::ZERO, |sum, place| sum + place);
                    ((sum / crowd.len() as f64).to_point(), merged(&carried))
                };
                if !crowded(cell_key) {
                    // Points that share a sixteenth of the cell are a quarter of a radius apart
                    // at most. One dot at their mean place is not told from them, and it
                    // thins a dense curve, whose cells have empty ones beside them.
                    let close = |first: &(u32, u32), second: &(u32, u32)| {
                        first.0 >> (shift - 4) == second.0 >> (shift - 4)
                    };
                    for close in run.chunk_by(close) {
                        if let [(_, index)] = close {
                            kept.push(points[*index as usize]);
                        } else {
                            kept.push(one_dot_for(close));
                        }
                    }
                    continue;
                }
                let (mean, together) = one_dot_for(run);
                let place = match crowds_are {
                    // The mean place keeps the weight where the points are.
                    Crowds::Added => mean,
                    // A dot in the middle covers the whole cell. Off the middle it leaves a
                    // sliver at the far corners, which shows as pinholes in a row of cells.
                    Crowds::Covering => {
                        let (column, row) = column_and_row(cell_key as u32);
                        Point::new(
                            extent.x0 + (f64::from(column) + 0.5) * cell.0,
                            extent.y0 + (f64::from(row) + 0.5) * cell.1,
                        )
                    }
                };
                crowds.push((place, together));
            }
            (kept.len() + crowds.len() <= most).then(|| Thinned {
                cell,
                points: Dots::new(kept),
                crowds: Dots::new(crowds),
            })
        };
        let level = &level;
        let shifts = 2 * (FINEST_GRID - FINEST_LEVEL)..=2 * (FINEST_GRID - COARSEST_LEVEL);
        let shifts: Vec<u32> = shifts.rev().collect();
        // A thread per level at once took every core, the two for the window included.
        let mut levels = Vec::new();
        for together in shifts.chunks(threads()) {
            let made: Vec<Option<Thinned<T>>> = thread::scope(|scope| {
                let made: Vec<_> = together
                    .iter()
                    .map(|shift| scope.spawn(move || level(*shift)))
                    .collect();
                let made = made.into_iter().map(|level| level.join());
                made.map(|level| level.expect("the caller's merge does not panic"))
                    .collect()
            });
            levels.extend(made);
        }
        levels.into_iter().map_while(|level| level).collect()
    }

    /// Returns what to paint as discs of `radius` cells in a grid of `columns` by `rows` that spans `over`.
    ///
    /// The first are points, each to paint as such a disc. With them may
    /// come the crowds of a level and how far it is from the middle of a
    /// cell of theirs to its corners. The level is the coarsest whose cells
    /// a disc of `radius` covers from the middle to the corners. When no
    /// level has cells that small, all the points come alone.
    fn for_discs(
        &self,
        columns: usize,
        rows: usize,
        over: Rect,
        radius: f64,
    ) -> (&Dots<T>, Option<(&Dots<T>, f64)>) {
        let across = columns as f64 / (over.x1 - over.x0);
        let down = rows as f64 / (over.y1 - over.y0);
        let to_corner =
            |level: &Thinned<T>| 0.5 * (level.cell.0 * across).hypot(level.cell.1 * down);
        match self.levels.iter().find(|level| to_corner(level) <= radius) {
            Some(level) => (&level.points, Some((&level.crowds, to_corner(level)))),
            None => (&self.all, None),
        }
    }
}

/// What the dots of a crowd do where they overlap, which decides how one dot may stand for them.
#[derive(Clone, Copy)]
enum Crowds {
    /// Translucent dots add up. The dot of a crowd carries their weight at their mean place.
    Added,
    /// Opaque dots cover each other. The dot of a crowd covers the crowd's cell from its middle.
    Covering,
}

impl Levels<f32> {
    /// Returns the points with their levels, for dots that are counted where they overlap.
    ///
    /// Each point carries a weight, 1 for a plain point. A cell with four
    /// points or more, with points in each of the eight cells around it,
    /// gets one dot at the mean place of its points, with their summed
    /// weight. In every other cell only points that lie within a quarter of
    /// the cell of each other share a dot, so the edge of a dense part stays
    /// as crisp as its points make it.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Levels;
    ///
    /// let counted = Levels::flat([((4.0, 2.0), 1.0f32)]).leveled();
    /// assert_eq!(counted.len(), 1);
    /// ```
    pub fn leveled(self) -> Self {
        self.leveled_from(LEAST_FOR_LEVELS, Crowds::Added, |weights| {
            weights.iter().sum()
        })
    }
}

impl Levels<[u8; 4]> {
    /// Returns the points with their levels, for opaque dots that cover each other.
    ///
    /// Where a cell and the eight around it hold four points to a cell or
    /// more among them, the cell gets one dot in its middle, in the color
    /// that `merged` returns for the colors of its points. They come in the
    /// order in which they are painted, from the least y to the greatest, so
    /// the last is the color of the dot on top, which is what the cell
    /// shows when every point is painted. In every other cell only points
    /// that lie within a quarter of the cell of each other share a dot.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Levels;
    ///
    /// let colored = Levels::flat([((4.0, 2.0), [255u8, 0, 0, 255])]);
    /// assert_eq!(colored.leveled(|colors| colors[colors.len() - 1]).len(), 1);
    /// ```
    pub fn leveled(self, merged: impl Fn(&[[u8; 4]]) -> [u8; 4] + Sync) -> Self {
        self.leveled_from(LEAST_FOR_LEVELS, Crowds::Covering, merged)
    }
}

impl<T> Levels<T> {
    /// Returns the number of points.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Levels;
    ///
    /// assert_eq!(Levels::flat([((0.0, 0.0), ())]).len(), 1);
    /// ```
    pub fn len(&self) -> usize {
        self.all.len()
    }

    /// Returns whether there is no point.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis_layout::raster::Levels;
    ///
    /// assert!(Levels::flat([((f64::NAN, 0.0), ())]).is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
}

/// Returns the low 16 bits with a zero bit after each, to weave a column and a row into one number.
fn spread(bits: u32) -> u64 {
    let mut bits = u64::from(bits);
    bits = (bits | bits << 8) & 0x00ff_00ff;
    bits = (bits | bits << 4) & 0x0f0f_0f0f;
    bits = (bits | bits << 2) & 0x3333_3333;
    (bits | bits << 1) & 0x5555_5555
}

/// Returns every other bit, the lowest first. It undoes [`spread`].
fn gathered(bits: u32) -> u32 {
    let mut bits = u64::from(bits) & 0x5555_5555;
    bits = (bits | bits >> 1) & 0x3333_3333;
    bits = (bits | bits >> 2) & 0x0f0f_0f0f;
    bits = (bits | bits >> 4) & 0x00ff_00ff;
    ((bits | bits >> 8) & 0xffff) as u32
}

/// Dots as they fall in a grid that spans a part of their plane.
struct Placed<'a, T> {
    dots: &'a Dots<T>,
    placing: Placing,
    /// The point of the plane at the grid's top left corner.
    origin: Point,
    /// The cells per unit of the plane, across and down. Negative where the axis runs against the grid.
    per_unit: (f64, f64),
    edges: Vec<usize>,
}

impl<'a, T> Placed<'a, T> {
    fn new(dots: &'a Dots<T>, placing: Placing, over: Rect) -> Self {
        let per_unit = (
            placing.columns as f64 / (over.x1 - over.x0),
            placing.rows as f64 / (over.y1 - over.y0),
        );
        let mut placed = Self {
            dots,
            placing,
            origin: over.origin(),
            per_unit,
            edges: Vec::new(),
        };
        let within = placed.near_rows(0, placing.rows);
        let row_of = |rank: usize| placed.row(dots.ys[within.start + rank]).max(0.0) as usize;
        placed.edges = placing.edges(within.len(), row_of);
        placed
    }

    /// Returns the row that `y` falls in, as a number with a fraction.
    fn row(&self, y: f64) -> f64 {
        (y - self.origin.y) * self.per_unit.1
    }

    /// Returns the ranks of the dots whose stamps may touch the rows from `first` up to `last`.
    fn near_rows(&self, first: usize, last: usize) -> Range<usize> {
        // One more than the reach, for the move to a quarter of a cell.
        let slack = (self.placing.reach + 1) as f64;
        let (least, most) = (first as f64 - slack, last as f64 + slack);
        let ys = &self.dots.ys;
        if self.per_unit.1 > 0.0 {
            let start = ys.partition_point(|y| self.row(*y) < least);
            start..ys.partition_point(|y| self.row(*y) <= most)
        } else if self.per_unit.1 < 0.0 {
            let start = ys.partition_point(|y| self.row(*y) > most);
            start..ys.partition_point(|y| self.row(*y) >= least)
        } else {
            0..0
        }
    }
}

impl<T: Copy + Sync> Stamps<T> for Placed<'_, T> {
    fn edges(&self) -> &[usize] {
        &self.edges
    }

    fn between(&self, first: usize, last: usize) -> impl Iterator<Item = Stamp<T>> {
        let dots = self.dots;
        self.near_rows(first, last).filter_map(move |rank| {
            let center = Point::new(
                (dots.xs[rank] - self.origin.x) * self.per_unit.0,
                self.row(dots.ys[rank]),
            );
            let (left, top, step) = self.placing.stamp(center)?;
            Some((left, top, step, dots.carried[rank]))
        })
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
    fn discs_that_crowd_a_few_rows_add_what_one_thread_adds() {
        // Bands cut by disc count are thinner here than a disc is tall.
        let center = |step: usize| ((step * 37 % 400) as f64 + 0.5, 150.0 + (step % 5) as f64);
        let centers: Vec<(f64, f64)> = (0..2 * DISCS_PER_THREAD).map(center).collect();
        let mut threaded = Coverage::new(400, 300);
        threaded.add_discs(centers.iter().copied(), 3.5);
        let mut alone = Coverage::new(400, 300);
        for few in centers.chunks(DISCS_PER_THREAD / 2) {
            alone.add_discs(few.iter().copied(), 3.5);
        }
        assert_eq!(threaded, alone);
        assert!(total(&threaded) > 0.0);
    }

    /// Clustered points, more than one thread's worth, and a part of their plane to look at.
    fn clustered() -> Vec<Point> {
        let point = |step: usize| {
            let (across, up) = ((step * 7919 % 1000) as f64, (step * 104_729 % 1000) as f64);
            // Squared, so that the points crowd toward one corner.
            Point::new(across * across / 4000.0 - 20.0, up * up / 5000.0 + 3.0)
        };
        (0..3 * DISCS_PER_THREAD).map(point).collect()
    }

    #[test]
    fn dots_add_what_their_discs_add_whichever_way_the_axes_run() {
        let points = clustered();
        let views = [
            Rect::new(-20.0, 203.0, 230.0, 3.0),
            Rect::new(10.0, 60.0, 90.0, 20.0),
            Rect::new(10.0, 20.0, 90.0, 60.0),
            Rect::new(90.0, 20.0, 10.0, 60.0),
        ];
        let dots = Dots::new(points.iter().map(|point| (*point, ())));
        let mut sorted = points.clone();
        sorted.sort_by(|first, second| first.y.total_cmp(&second.y));
        for over in views {
            let center = |point: &Point| {
                Point::new(
                    (point.x - over.x0) * (400.0 / (over.x1 - over.x0)),
                    (point.y - over.y0) * (300.0 / (over.y1 - over.y0)),
                )
            };
            let mut as_dots = Coverage::new(400, 300);
            as_dots.add_dots(&dots, over, 2.6);
            let mut as_discs = Coverage::new(400, 300);
            for few in sorted.chunks(DISCS_PER_THREAD / 2) {
                as_discs.add_discs(few.iter().map(center), 2.6);
            }
            assert_eq!(as_dots, as_discs);
            assert!(total(&as_dots) > 0.0);
        }
    }

    #[test]
    fn colored_dots_paint_what_their_discs_paint_from_the_least_y_up() {
        let points = clustered();
        let color = |point: &Point| {
            let opacity = if (point.x as usize).is_multiple_of(3) {
                140
            } else {
                255
            };
            [point.x as u8, point.y as u8, 77, opacity]
        };
        let dots = Dots::new(points.iter().map(|point| (*point, color(point))));
        let mut sorted = points.clone();
        sorted.sort_by(|first, second| first.y.total_cmp(&second.y));
        for over in [
            Rect::new(-20.0, 203.0, 230.0, 3.0),
            Rect::new(10.0, 20.0, 90.0, 60.0),
        ] {
            let disc = |point: &Point| {
                let center = Point::new(
                    (point.x - over.x0) * (400.0 / (over.x1 - over.x0)),
                    (point.y - over.y0) * (300.0 / (over.y1 - over.y0)),
                );
                (center, color(point))
            };
            let mut as_dots = Painting::new(400, 300);
            as_dots.add_dots(&dots, over, 2.6);
            let mut as_discs = Painting::new(400, 300);
            for few in sorted.chunks(DISCS_PER_THREAD / 2) {
                as_discs.add_discs(few.iter().map(disc), 2.6);
            }
            assert_eq!(as_dots, as_discs);
        }
    }

    #[test]
    fn dots_over_a_part_of_the_plane_without_width_or_height_add_nothing() {
        let dots = Dots::new([((1.0, 1.0), ())]);
        let mut coverage = Coverage::new(8, 8);
        coverage.add_dots(&dots, Rect::new(0.0, 4.0, 0.0, 0.0), 2.0);
        coverage.add_dots(&dots, Rect::new(0.0, 4.0, 4.0, 4.0), 2.0);
        assert_eq!(total(&coverage), 0.0);
    }

    /// Points that thin out from a middle, with no two at one place.
    fn scattered() -> Vec<Point> {
        let mut state = 12345u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut bell = move || next() + next() + next() - 1.5;
        (0..3 * DISCS_PER_THREAD)
            .map(|_| Point::new(105.0 + 80.0 * bell(), 103.0 + 60.0 * bell()))
            .collect()
    }

    fn counted(points: &[Point]) -> Levels<f32> {
        let weighted = points.iter().map(|point| (*point, 1.0));
        Levels::of_at_least(0, weighted, Crowds::Added, |weights| weights.iter().sum())
    }

    #[test]
    fn many_items_sorted_on_threads_are_in_order() {
        let mut state = 7u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 40) as i64 - (1 << 23)
        };
        // Not a multiple of any thread count, so the last run is short.
        let items: Vec<(i64, usize)> = (0..9 * DISCS_PER_THREAD + 7)
            .map(|place| (next() % 1000, place))
            .collect();
        let mut expected = items.clone();
        expected.sort();
        assert_eq!(sorted_on_threads(items), expected);
        assert_eq!(sorted_on_threads(vec![3, 1, 2]), [1, 2, 3]);
        assert_eq!(sorted_on_threads(Vec::<u8>::new()), []);
    }

    #[test]
    fn dots_with_the_same_y_keep_their_order_and_negative_y_comes_first() {
        let dots = Dots::new([
            ((0.0, 2.0), 'a'),
            ((1.0, -3.0), 'b'),
            ((2.0, 2.0), 'c'),
            ((3.0, -0.0), 'd'),
            ((4.0, 0.0), 'e'),
        ]);
        assert_eq!(dots.carried, ['b', 'd', 'e', 'a', 'c']);
        assert_eq!(dots.ys, [-3.0, -0.0, 0.0, 2.0, 2.0]);
    }

    #[test]
    fn the_kept_part_has_the_points_and_the_levels_of_that_part() {
        let points = scattered();
        let levels = counted(&points);
        assert!(!levels.levels.is_empty());
        let left = |point: Point| point.x < 100.0;
        let kept = levels.kept(left, |weight| 2.0 * weight);

        let expected = points.iter().filter(|point| left(**point));
        let expected = Dots::new(expected.map(|point| (*point, 2.0f32)));
        assert_eq!(kept.all, expected);
        assert_eq!(kept.levels.len(), levels.levels.len());
        for (part, whole) in kept.levels.iter().zip(&levels.levels) {
            assert_eq!(part.cell, whole.cell);
            assert!(
                part.points
                    .xs
                    .iter()
                    .chain(&part.crowds.xs)
                    .all(|x| *x < 100.0)
            );
            // A crowd keeps the weight of all its points, doubled as every weight is.
            let weight = |dots: &Dots<f32>| dots.carried.iter().sum::<f32>();
            let in_part = weight(&part.points) + weight(&part.crowds);
            let of_whole = 2.0 * (weight(&whole.points) + weight(&whole.crowds));
            assert!(in_part > 0.3 * of_whole && in_part < 0.7 * of_whole);
            assert!(part.crowds.ys.is_sorted());
        }
        assert!(levels.kept(|_| false, |weight| weight).is_empty());
    }

    #[test]
    fn few_points_get_no_levels_and_add_what_their_dots_add() {
        let points = clustered();
        let levels = Levels::flat(points.iter().map(|point| (*point, 1.0))).leveled();
        assert!(levels.levels.is_empty());
        let over = Rect::new(-20.0, 203.0, 230.0, 3.0);
        let mut by_level = Coverage::new(400, 300);
        by_level.add_levels(&levels, over, 6.0);
        let mut one_by_one = Coverage::new(400, 300);
        one_by_one.add_dots(
            &Dots::new(points.iter().map(|point| (*point, ()))),
            over,
            6.0,
        );
        assert_eq!(by_level, one_by_one);
    }

    #[test]
    fn a_level_merges_a_crowd_among_neighbors_and_keeps_every_other_point() {
        // The coarsest grid has cells of 1 by 1 here. A hundred points crowd one cell, each of
        // the eight cells around it holds four, and thirty more crowd a cell that stands alone.
        // Only the first cell is crowded with points in every cell around it.
        let mut points = vec![Point::new(0.0, 0.0), Point::new(64.0, 64.0)];
        let crowd = |count: u32, x: f64, y: f64| {
            (0..count).map(move |step| Point::new(x + 0.004 * f64::from(step), y))
        };
        points.extend(crowd(100, 10.1, 20.5));
        points.extend(crowd(30, 40.1, 50.5));
        let around = (-1..=1).flat_map(|down| (-1..=1).map(move |across| (across, down)));
        let around = around.filter(|offset| *offset != (0, 0));
        points.extend(
            around.flat_map(|(across, down)| {
                crowd(4, 10.5 + f64::from(across), 20.5 + f64::from(down))
            }),
        );
        let levels = counted(&points);
        let coarsest = &levels.levels[0];
        assert_eq!(coarsest.cell, (1.0, 1.0));
        // The two points far away, and one dot each for the points that lie close together:
        // the eight groups of four and the thirty.
        assert_eq!(coarsest.points.len(), 2 + 8 + 1);
        assert_eq!(
            coarsest.points.carried.iter().sum::<f32>(),
            2.0 + 32.0 + 30.0
        );
        assert_eq!(coarsest.crowds.len(), 1);
        // The dot lies at the mean place of the points, which are in the left half of the cell.
        assert!((coarsest.crowds.xs[0] - 10.298).abs() < 1e-12);
        assert_eq!(coarsest.crowds.ys[0], 20.5);
        assert_eq!(coarsest.crowds.carried[0], 100.0);
    }

    #[test]
    fn every_level_stands_for_all_the_points_and_none_keeps_most_of_them() {
        let points = scattered();
        let levels = counted(&points);
        assert!(levels.levels.len() > 1);
        for level in &levels.levels {
            let weights = level.crowds.carried.iter().chain(&level.points.carried);
            assert_eq!(weights.sum::<f32>() as usize, points.len());
            assert!(level.points.len() + level.crowds.len() <= points.len() / 4 * 3);
        }
        let size = |level: &Thinned<f32>| level.points.len() + level.crowds.len();
        let sizes: Vec<usize> = levels.levels.iter().map(size).collect();
        assert!(sizes.is_sorted());
    }

    #[test]
    fn a_view_takes_the_coarsest_level_whose_cells_a_disc_covers() {
        let points = scattered();
        let levels = counted(&points);
        // A cell of the coarsest level is under 6.2 by 5 pixels here, 4 pixels from middle to corner.
        let over = Rect::new(-20.0, 203.0, 230.0, 3.0);
        let cell_of = |radius: f64| {
            let (points, _) = levels.for_discs(400, 300, over, radius);
            let mut all = levels.levels.iter();
            let level = all.find(|level| std::ptr::eq(&level.points, points));
            level.map(|level| level.cell.0)
        };
        let coarsest = levels.levels[0].cell.0;
        assert_eq!(cell_of(4.5), Some(coarsest));
        assert_eq!(cell_of(2.5), Some(coarsest / 2.0));
        assert_eq!(cell_of(1e-3), None);
    }

    #[test]
    fn the_discs_of_crowds_leave_no_seams() {
        // Points all over a square, so many that every cell away from its rim is a crowd.
        let mut state = 99u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let points: Vec<Point> = (0..400_000)
            .map(|_| Point::new(100.0 * next(), 100.0 * next()))
            .collect();
        let opaque = [10, 20, 30, 255];
        let colored = points.iter().map(|point| (*point, opaque));
        let levels = Levels::of_at_least(0, colored, Crowds::Covering, |colors| colors[0]);
        // The square is 300 by 150 pixels, so its cells are twice as wide as high.
        let over = Rect::new(-10.0, 110.0, 110.0, -10.0);
        for radius in [0.75, 1.1, 1.5, 2.6] {
            let (_, crowds) = levels.for_discs(360, 180, over, radius);
            assert!(crowds.is_some_and(|(crowds, _)| !crowds.is_empty()));
            let mut painting = Painting::new(360, 180);
            painting.add_levels(&levels, over, radius);
            let pixels = painting.into_pixels();
            let inside = (30..150).flat_map(|row| (60..300).map(move |column| 360 * row + column));
            let clear = inside
                .filter(|pixel| pixels[4 * pixel..][..4] != opaque)
                .count();
            // Painting every point leaves none clear. A level may miss a cell
            // that holds few points by chance, among cells that hold few too.
            assert!(clear <= 3, "{clear} clear pixels at radius {radius}");
        }
    }

    #[test]
    fn a_level_covers_what_the_points_cover() {
        let points = scattered();
        let levels = counted(&points);
        let over = Rect::new(-20.0, 203.0, 230.0, 3.0);
        let covered = |coverage: &Coverage| -> Vec<bool> {
            coverage.cells().iter().map(|cell| *cell >= 0.5).collect()
        };
        for radius in [1.2, 2.5, 4.5] {
            let mut by_level = Coverage::new(400, 300);
            by_level.add_levels(&levels, over, radius);
            let mut one_by_one = Coverage::new(400, 300);
            one_by_one.add_dots(
                &Dots::new(points.iter().map(|point| (*point, ()))),
                over,
                radius,
            );
            assert_ne!(by_level, one_by_one);
            let (level, all) = (covered(&by_level), covered(&one_by_one));
            let differing = level
                .iter()
                .zip(&all)
                .filter(|(level, all)| level != all)
                .count();
            let filled = all.iter().filter(|covered| **covered).count();
            assert!(
                differing * 100 < filled,
                "{differing} of {filled} at radius {radius}"
            );
        }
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

    fn grays() -> Ramp {
        Ramp::new(
            (0.0, 255.0),
            (0..=255).map(|shade| [shade, shade, shade, 255]),
        )
    }

    const DARK: [u8; 4] = [0, 0, 0, 255];
    const LIGHT: [u8; 4] = [255, 255, 255, 255];

    #[test]
    fn large_cells_keep_their_color_and_small_ones_blend() {
        let cells = Cells::new(2, [0.0, 255.0, 255.0, 0.0]);

        let large = cells
            .painted(4, 4, Rect::new(0.0, 0.0, 4.0, 4.0), &grays())
            .into_pixels();
        assert_eq!(large[..16], [DARK, DARK, LIGHT, LIGHT].concat());
        assert_eq!(large[48..], [LIGHT, LIGHT, DARK, DARK].concat());

        let small = cells
            .painted(1, 1, Rect::new(0.0, 0.0, 1.0, 1.0), &grays())
            .into_pixels();
        assert_eq!(small, [128, 128, 128, 255]);

        let aside = cells
            .painted(4, 2, Rect::new(2.0, 0.0, 4.0, 2.0), &grays())
            .into_pixels();
        assert_eq!(aside[..16], [[0; 4], [0; 4], DARK, LIGHT].concat());
        assert_eq!(aside[16..], [[0; 4], [0; 4], LIGHT, DARK].concat());
    }

    #[test]
    fn many_cells_on_several_threads_match_the_cells() {
        let side = 600;
        let cells = Cells::new(side, (0..side * side).map(|cell| (cell % 251) as f32));
        let whole = Rect::new(0.0, 0.0, side as f64, side as f64);
        let pixels = cells.painted(side, side, whole, &grays()).into_pixels();
        let shades = pixels.as_chunks::<4>().0.iter().enumerate();
        assert_eq!(pixels.len(), 4 * side * side);
        assert!(
            shades
                .into_iter()
                .all(|(cell, pixel)| pixel[0] == (cell % 251) as u8)
        );
    }

    #[test]
    fn values_past_the_last_full_row_are_left_out() {
        let cells = Cells::new(3, [9.0; 8]);
        assert_eq!((cells.columns(), cells.rows()), (3, 2));
        let none = Cells::new(0, [9.0; 8]);
        assert_eq!((none.columns(), none.rows()), (0, 0));
        let unit = Rect::new(0.0, 0.0, 2.0, 1.0);
        assert_eq!(none.painted(2, 1, unit, &grays()).into_pixels(), [0; 8]);
    }

    #[test]
    fn a_missing_cell_is_clear_and_left_out_of_a_mean() {
        let cells = Cells::new(2, [f32::NAN, 100.0, 200.0, f32::NAN]);
        let each = cells
            .painted(2, 2, Rect::new(0.0, 0.0, 2.0, 2.0), &grays())
            .into_pixels();
        assert_eq!(each[..8], [[0; 4], [100, 100, 100, 255]].concat());
        let all = cells
            .painted(1, 1, Rect::new(0.0, 0.0, 1.0, 1.0), &grays())
            .into_pixels();
        assert_eq!(all, [150, 150, 150, 255]);
        let gone = Cells::new(1, [f32::NAN]);
        assert_eq!(
            gone.painted(1, 1, Rect::new(0.0, 0.0, 1.0, 1.0), &grays())
                .into_pixels(),
            [0; 4]
        );
    }

    #[test]
    fn a_far_view_of_a_large_grid_shows_the_means_of_its_cells() {
        // A ramp along x, the same in every row, so the mean of any block is known.
        let (columns, rows) = (4096, 512);
        let value = |cell: usize| (cell % columns) as f32 * 255.0 / (columns - 1) as f32;
        let cells = Cells::new(columns, (0..columns * rows).map(value));
        assert!(cells.levels.len() > 4);
        let pixels = cells
            .painted(64, 8, Rect::new(0.0, 0.0, 64.0, 8.0), &grays())
            .into_pixels();
        for (pixel, shade) in pixels.as_chunks::<4>().0.iter().enumerate() {
            let middle = ((pixel % 64) as f32 + 0.5) / 64.0 * 255.0;
            assert!(
                (f32::from(shade[0]) - middle).abs() <= 2.5,
                "pixel {pixel}: {}",
                shade[0]
            );
        }
    }

    #[test]
    fn a_long_thin_grid_keeps_its_rows_while_its_columns_are_halved() {
        // Two rows, dark over light, a hundred thousand columns wide.
        let columns = 100_000;
        let cells = Cells::new(
            columns,
            (0..2 * columns).map(|cell| if cell < columns { 0.0 } else { 255.0 }),
        );
        let coarse: Vec<(usize, usize)> = cells
            .levels
            .iter()
            .map(|level| (level.columns, level.rows))
            .collect();
        assert_eq!(coarse[..3], [(100_000, 2), (50_000, 2), (25_000, 2)]);
        assert!(coarse.iter().all(|(_, rows)| *rows == 2));
        let pixels = cells
            .painted(8, 4, Rect::new(0.0, 0.0, 8.0, 4.0), &grays())
            .into_pixels();
        assert_eq!(pixels[..4], DARK);
        assert_eq!(pixels[4 * 8 * 3..][..4], LIGHT);
    }

    #[test]
    fn the_greatest_or_the_least_cell_can_stand_for_a_pixel() {
        let spike = |cell: usize| if cell == 70_000 { 255.0 } else { 10.0 };
        let cells = Cells::new(512, (0..512 * 512).map(spike));
        let far = Rect::new(0.0, 0.0, 4.0, 4.0);
        let shades = |cells: &Cells| {
            let pixels = cells.painted(4, 4, far, &grays()).into_pixels();
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .map(|pixel| pixel[0])
                .collect::<Vec<u8>>()
        };
        assert!(shades(&cells).iter().all(|shade| *shade <= 11));
        let highest = cells.clone().aggregated(Aggregate::Max);
        assert_eq!(
            shades(&highest)
                .iter()
                .filter(|shade| **shade == 255)
                .count(),
            1
        );
        let lowest = cells.aggregated(Aggregate::Min);
        assert!(shades(&lowest).iter().all(|shade| *shade == 10));
    }

    #[test]
    fn a_ramp_takes_the_nearest_color_and_holds_its_ends() {
        let ramp = Ramp::new((10.0, 20.0), [[1; 4], [2; 4], [3; 4]]);
        assert_eq!(
            [10.0, 12.4, 12.6, 15.0, 17.6, 20.0].map(|value| ramp.color(value)[0]),
            [1, 1, 2, 2, 3, 3]
        );
        assert_eq!((ramp.color(-99.0), ramp.color(99.0)), ([1; 4], [3; 4]));
        assert_eq!(ramp.color(f32::NAN), [0; 4]);
        assert_eq!(Ramp::new((0.0, 1.0), []).color(0.5), [0; 4]);
        assert_eq!(Ramp::new((5.0, 5.0), [[7; 4], [8; 4]]).color(5.0), [7; 4]);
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
