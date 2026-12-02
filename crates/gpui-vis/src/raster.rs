//! Marks painted as one image, for charts with more marks than pixels.
//!
//! [`Coverage`] counts the dots over each pixel, [`Painting`] gives each dot a color and [`Cells`]
//! holds a grid of colors. [`Raster`] is the image made of any of them.

use std::{cell::RefCell, num::NonZero, ops::Range, rc::Rc, sync::Arc, thread};

use gpui::{App, Global, Hsla, RenderImage, Rgba};
pub use gpui_vis_layout::raster::{Coverage, Painting};
use image::{Frame as ImageFrame, RgbaImage};
use kurbo::{Rect, Size};

use crate::frame::{Draw, Frame};

/// How finely a cell's coverage is told apart. `Coverage` adds sixteenths.
const STEPS_PER_DISC: f32 = 16.0;
/// The coverage past which a cell is as opaque as it gets.
const DEEPEST: usize = 64;
/// The fewest cells that are worth a thread of their own.
const CELLS_PER_THREAD: usize = 100_000;
const MOST_THREADS: usize = 8;

/// An image of many marks, made once and drawn on every frame.
///
/// GPUI takes a chart's shapes anew on each frame, so a chart with a million
/// dots spends the frame on its dots. An image costs the same whatever it
/// shows. [`Frame::rasterized_dots`] makes one. Keep it in the view and make
/// it again only when the data, the scales or the frame's size change.
///
/// A clone shares the image. The window lets go of the image after the last
/// clone is dropped, when a chart next paints.
///
/// # Examples
///
/// ```no_run
/// use std::{cell::RefCell, rc::Rc};
///
/// use gpui_vis::{Raster, chart};
///
/// let kept: Rc<RefCell<Option<Raster>>> = Rc::default();
/// let element = chart(move |frame| {
///     let centers = (0..1_000_000).map(|step| (f64::from(step % 800), f64::from(step % 599)));
///     let raster = kept
///         .borrow_mut()
///         .get_or_insert_with(|| frame.rasterized_dots(centers, 1.0, gpui::blue().opacity(0.5)))
///         .clone();
///     frame.draw(&raster);
/// });
/// ```
#[derive(Clone)]
pub struct Raster {
    held: Rc<Held>,
    /// In the pixels of the frame it was made for.
    size: Size,
}

/// The image, and where it goes when the last `Raster` that shows it is dropped.
struct Held {
    image: Arc<RenderImage>,
    discarded: Discarded,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.discarded.0.borrow_mut().push(self.image.clone());
    }
}

/// Images that no `Raster` shows any longer but that a window's atlas may still hold.
///
/// Dropping a value cannot reach the window, so a chart empties this list when it paints.
#[derive(Clone, Default)]
pub(crate) struct Discarded(Rc<RefCell<Vec<Arc<RenderImage>>>>);

impl Global for Discarded {}

impl Discarded {
    /// Returns the images dropped since the last call.
    pub(crate) fn take(cx: &App) -> Vec<Arc<RenderImage>> {
        let discarded = cx.try_global::<Self>();
        discarded.map_or_else(Vec::new, |discarded| discarded.0.take())
    }
}

/// The grid that the last raster was made from, kept for its memory.
#[derive(Default)]
pub(crate) struct Scratch(pub(crate) Coverage);

impl Global for Scratch {}

impl Raster {
    /// Colors `coverage` with `fill` and returns it as an image that draws `size` large.
    ///
    /// A cell that one disc covers gets the fill's opacity. Each further disc
    /// shows through as much as a second coat of the same paint would.
    pub(crate) fn of_dots(coverage: &Coverage, fill: Hsla, size: Size, cx: &mut App) -> Self {
        let fill = Rgba::from(fill);
        let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
        let opacity = |step: usize| {
            let discs = step as f32 / STEPS_PER_DISC;
            let seen_through =
                (1.0 - fill.a * discs.min(1.0)) * (1.0 - fill.a).powf((discs - 1.0).max(0.0));
            byte(1.0 - seen_through)
        };
        let deepest = DEEPEST * STEPS_PER_DISC as usize;
        let opacities: Vec<u8> = (0..=deepest).map(opacity).collect();
        // The image is BGRA. A clear cell keeps the fill's color, so that
        // blending it with its neighbors does not darken a dot's rim.
        let mut bytes =
            [byte(fill.b), byte(fill.g), byte(fill.r), 0].repeat(coverage.cells().len());
        let threads = thread::available_parallelism().map_or(1, NonZero::get);
        let cells_per_thread = coverage
            .cells()
            .len()
            .div_ceil(threads.min(MOST_THREADS))
            .max(1);
        let cells = coverage.cells().chunks(cells_per_thread);
        thread::scope(|scope| {
            let opacities = &opacities;
            for (pixels, cells) in bytes.chunks_mut(4 * cells_per_thread).zip(cells) {
                let mut color = move || {
                    for (pixel, discs) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(cells) {
                        let step = (discs * STEPS_PER_DISC).round() as usize;
                        pixel[3] = opacities[step.min(deepest)];
                    }
                };
                if cells.len() < CELLS_PER_THREAD {
                    color();
                } else {
                    scope.spawn(color);
                }
            }
        });
        Self::of_bytes(coverage.columns(), coverage.rows(), bytes, size, cx)
    }

    /// Returns an image of `columns` by `rows` BGRA pixels that draws `size` large.
    fn of_bytes(columns: usize, rows: usize, bytes: Vec<u8>, size: Size, cx: &mut App) -> Self {
        let pixels =
            RgbaImage::from_raw(columns as u32, rows as u32, bytes).expect("four bytes per pixel");
        Self {
            held: Rc::new(Held {
                image: Arc::new(RenderImage::new([ImageFrame::new(pixels)])),
                discarded: cx.default_global::<Discarded>().clone(),
            }),
            size,
        }
    }

    /// Returns `painting` as an image that draws `size` large. Its colors are blue, green, red and opacity.
    pub(crate) fn of_painting(painting: Painting, size: Size, cx: &mut App) -> Self {
        let (columns, rows) = (painting.columns(), painting.rows());
        Self::of_bytes(columns, rows, painting.into_pixels(), size, cx)
    }

    /// Returns an image of `columns` by `rows` pixels that shows `cells` stretched over `over`.
    ///
    /// `over` is in pixels of the image. A pixel takes the mean color of the
    /// cells it touches, so small cells blend and large ones keep a sharp edge.
    /// A pixel outside `over` is clear.
    pub(crate) fn of_cells(
        cells: &Cells,
        (columns, rows): (usize, usize),
        over: Rect,
        size: Size,
        cx: &mut App,
    ) -> Self {
        let across = touched(columns, over.x0, over.width(), cells.columns);
        let down = touched(rows, over.y0, over.height(), cells.rows);
        let mut bytes = vec![0; 4 * columns * rows];
        let threads = thread::available_parallelism().map_or(1, NonZero::get);
        let rows_per_thread = rows.div_ceil(threads.min(MOST_THREADS)).max(1);
        let bands = bytes.chunks_mut((4 * columns * rows_per_thread).max(1));
        thread::scope(|scope| {
            let across = &across;
            for (band, down) in bands.zip(down.chunks(rows_per_thread)) {
                let mut color = move || {
                    let lines = band.chunks_mut((4 * columns).max(1));
                    for (line, cell_rows) in lines.zip(down) {
                        let pixels = line.as_chunks_mut::<4>().0.iter_mut();
                        for (pixel, cell_columns) in pixels.zip(across) {
                            *pixel = cells.mean(cell_columns.clone(), cell_rows.clone());
                        }
                    }
                };
                if columns * rows < CELLS_PER_THREAD {
                    color();
                } else {
                    scope.spawn(color);
                }
            }
        });
        Self::of_bytes(columns, rows, bytes, size, cx)
    }

    /// Returns something that draws this image stretched over `area`, in the frame's coordinates.
    ///
    /// The GPU stretches the image, which costs nothing per frame. A chart
    /// that zooms or pans can draw its last image this way while the gesture
    /// lasts, and make a sharp one when it ends.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Rect, chart};
    ///
    /// let element = chart(|frame| {
    ///     let raster = frame.rasterized_dots([(40.0, 30.0)], 3.0, gpui::blue());
    ///     let twice = Rect::new(0.0, 0.0, 2.0 * frame.width(), 2.0 * frame.height());
    ///     frame.clipped().draw(raster.stretched_over(twice));
    /// });
    /// ```
    pub fn stretched_over(&self, area: Rect) -> impl Draw + use<> {
        Stretched {
            raster: self.clone(),
            area,
        }
    }

    pub(crate) fn image(&self) -> Arc<RenderImage> {
        self.held.image.clone()
    }
}

impl Draw for &Raster {
    /// Draws the image from the frame's top left corner, as large as the frame it was made for.
    fn draw(self, frame: &mut Frame<'_>) {
        let area = Rect::from_origin_size((frame.x_range().0, frame.y_range().1), self.size);
        frame.image(self.clone(), area);
    }
}

struct Stretched {
    raster: Raster,
    area: Rect,
}

impl Draw for Stretched {
    fn draw(self, frame: &mut Frame<'_>) {
        frame.image(self.raster, self.area);
    }
}

/// A grid of colored cells, such as a heatmap, kept ready to become an image.
///
/// A chart with a million cells cannot hand GPUI a rectangle each. It makes
/// a `Cells` once and turns it into a [`Raster`] with
/// [`Frame::rasterized_cells`] whenever the view changes.
///
/// # Examples
///
/// ```
/// use gpui_vis::{palette, raster::Cells};
///
/// let values = (0..6).map(|step| f64::from(step) / 5.0);
/// let cells = Cells::new(3, values.map(palette::viridis));
/// assert_eq!((cells.columns(), cells.rows()), (3, 2));
/// ```
#[derive(Clone)]
pub struct Cells {
    columns: usize,
    rows: usize,
    /// Row by row, the top row first, each as blue, green, red and opacity.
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
    /// use gpui_vis::raster::Cells;
    ///
    /// let cells = Cells::new(2, [gpui::red(), gpui::green(), gpui::blue(), gpui::white(), gpui::black()]);
    /// assert_eq!((cells.columns(), cells.rows()), (2, 2));
    /// ```
    pub fn new(columns: usize, colors: impl IntoIterator<Item = Hsla>) -> Self {
        let mut colors: Vec<[u8; 4]> = colors.into_iter().map(bgra).collect();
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
    /// use gpui_vis::raster::Cells;
    ///
    /// assert_eq!(Cells::new(4, [gpui::red(); 12]).columns(), 4);
    /// ```
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the number of rows.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::raster::Cells;
    ///
    /// assert_eq!(Cells::new(4, [gpui::red(); 12]).rows(), 3);
    /// ```
    pub fn rows(&self) -> usize {
        self.rows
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

/// Returns `color` as blue, green, red and opacity, the byte order of a GPUI image.
pub(crate) fn bgra(color: Hsla) -> [u8; 4] {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    let color = Rgba::from(color);
    [byte(color.b), byte(color.g), byte(color.r), byte(color.a)]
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

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    /// Returns the pixels of a raster of `coverage`, each as blue, green, red and opacity.
    fn pixels(cx: &mut TestAppContext, coverage: &Coverage, fill: Hsla) -> Vec<[u8; 4]> {
        let raster = cx.update(|cx| Raster::of_dots(coverage, fill, Size::new(4.0, 1.0), cx));
        let image = raster.image();
        let bytes = image.as_bytes(0).expect("one frame");
        bytes.as_chunks::<4>().0.to_vec()
    }

    #[gpui::test]
    fn a_cell_is_as_opaque_as_that_many_coats_of_the_fill(cx: &mut TestAppContext) {
        let mut coverage = Coverage::new(4, 1);
        coverage.add_discs([(1.5, 0.5), (2.5, 0.5), (2.5, 0.5)], 0.75);
        let half_blue = gpui::rgb(0x0000ff).opacity(0.5).into();
        let cells = pixels(cx, &coverage, half_blue);
        // One disc covers its cell and a quarter of each neighbor.
        assert_eq!(coverage.cells(), [0.25, 1.5, 2.25, 0.5]);
        let opacity = |coats: f32| (255.0 * (1.0 - 0.5f32.powf(coats))).round() as u8;
        assert_eq!(cells[1], [255, 0, 0, opacity(1.5)]);
        assert_eq!(cells[2], [255, 0, 0, opacity(2.25)]);
        // Less than one disc is a share of one coat.
        assert_eq!(cells[0], [255, 0, 0, 32]);
        assert_eq!(cells[3], [255, 0, 0, 64]);
    }

    #[gpui::test]
    fn a_clear_cell_keeps_the_color_and_an_opaque_fill_stays_smooth(cx: &mut TestAppContext) {
        let mut coverage = Coverage::new(4, 1);
        coverage.add_discs([(1.5, 0.5)], 0.75);
        let cells = pixels(cx, &coverage, gpui::rgb(0xff8000).into());
        assert_eq!(cells[3], [0, 128, 255, 0]);
        assert_eq!(cells[1], [0, 128, 255, 255]);
        assert_eq!(cells[0], [0, 128, 255, 64]);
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

    fn cell_pixels(
        cx: &mut TestAppContext,
        cells: &Cells,
        image: (usize, usize),
        over: Rect,
    ) -> Vec<[u8; 4]> {
        let size = Size::new(image.0 as f64, image.1 as f64);
        let raster = cx.update(|cx| Raster::of_cells(cells, image, over, size, cx));
        let image = raster.image();
        image
            .as_bytes(0)
            .expect("one frame")
            .as_chunks::<4>()
            .0
            .to_vec()
    }

    #[gpui::test]
    fn large_cells_keep_their_color_and_small_ones_blend(cx: &mut TestAppContext) {
        let (black, white) = (gpui::black(), gpui::white());
        let cells = Cells::new(2, [black, white, white, black]);
        let (dark, light) = ([0, 0, 0, 255], [255, 255, 255, 255]);

        let large = cell_pixels(cx, &cells, (4, 4), Rect::new(0.0, 0.0, 4.0, 4.0));
        assert_eq!(large[..4], [dark, dark, light, light]);
        assert_eq!(large[12..], [light, light, dark, dark]);

        let small = cell_pixels(cx, &cells, (1, 1), Rect::new(0.0, 0.0, 1.0, 1.0));
        assert_eq!(small, [[128, 128, 128, 255]]);

        let aside = cell_pixels(cx, &cells, (4, 2), Rect::new(2.0, 0.0, 4.0, 2.0));
        assert_eq!(aside[..4], [[0; 4], [0; 4], dark, light]);
        assert_eq!(aside[4..], [[0; 4], [0; 4], light, dark]);
    }

    #[gpui::test]
    fn many_cells_on_several_threads_match_the_cells(cx: &mut TestAppContext) {
        let side = 400;
        let shade = |cell: usize| gpui::rgb(((cell % 251) as u32) << 8).into();
        let cells = Cells::new(side, (0..side * side).map(shade));
        let whole = Rect::new(0.0, 0.0, side as f64, side as f64);
        let pixels = cell_pixels(cx, &cells, (side, side), whole);
        assert_eq!(pixels.len(), side * side);
        assert!(
            pixels
                .iter()
                .enumerate()
                .all(|(cell, pixel)| *pixel == [0, (cell % 251) as u8, 0, 255])
        );
    }

    #[test]
    fn colors_past_the_last_full_row_are_left_out() {
        let cells = Cells::new(3, [gpui::red(); 8]);
        assert_eq!(
            (cells.columns(), cells.rows(), cells.colors.len()),
            (3, 2, 6)
        );
        let none = Cells::new(0, [gpui::red(); 8]);
        assert_eq!((none.columns(), none.rows()), (0, 0));
    }

    #[gpui::test]
    fn the_last_clone_to_go_discards_the_image(cx: &mut TestAppContext) {
        let coverage = Coverage::new(2, 2);
        let raster =
            cx.update(|cx| Raster::of_dots(&coverage, gpui::red(), Size::new(2.0, 2.0), cx));
        let (image, clone) = (raster.image(), raster.clone());
        drop(raster);
        assert!(cx.update(|cx| Discarded::take(cx)).is_empty());
        drop(clone);
        assert_eq!(cx.update(|cx| Discarded::take(cx)), [image]);
        assert!(cx.update(|cx| Discarded::take(cx)).is_empty());
    }
}
