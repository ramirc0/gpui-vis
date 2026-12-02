//! Marks painted as one image, for charts with more marks than pixels.
//!
//! [`Coverage`] counts the marks over each pixel. [`Raster`] is the image made of it.

use std::{cell::RefCell, num::NonZero, rc::Rc, sync::Arc, thread};

use gpui::{App, Global, Hsla, RenderImage, Rgba};
pub use gpui_vis_layout::raster::Coverage;
use image::{Frame as ImageFrame, RgbaImage};
use kurbo::Size;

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
        let (columns, rows) = (coverage.columns() as u32, coverage.rows() as u32);
        let pixels = RgbaImage::from_raw(columns, rows, bytes).expect("four bytes per cell");
        Self {
            held: Rc::new(Held {
                image: Arc::new(RenderImage::new([ImageFrame::new(pixels)])),
                discarded: cx.default_global::<Discarded>().clone(),
            }),
            size,
        }
    }

    pub(crate) fn image(&self) -> Arc<RenderImage> {
        self.held.image.clone()
    }

    pub(crate) fn size(&self) -> Size {
        self.size
    }
}

impl Draw for &Raster {
    /// Draws the image from the frame's top left corner, as large as the frame it was made for.
    fn draw(self, frame: &mut Frame<'_>) {
        frame.image(self.clone());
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
