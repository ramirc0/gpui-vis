//! Marks painted as one image, for charts with more marks than pixels.
//!
//! [`Coverage`] counts the dots over each pixel, [`Painting`] gives each dot a color and [`Cells`]
//! holds a grid of numbers, colored through a [`Ramp`]. Each ends as the pixels of a [`Painting`], which may be made on any
//! thread. [`Frame::rasterized`] turns a painting into a [`Raster`], the image a chart draws.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use gpui::{App, Global, Hsla, RenderImage, Rgba};
pub use gpui_vis_layout::raster::{Aggregate, Cells, Coverage, Dots, Levels, Painting, Ramp};
use image::{Frame as ImageFrame, RgbaImage};
use kurbo::{Rect, Size};

use crate::frame::{Draw, Frame};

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
    /// Returns `painting` as an image that draws `size` large. Its colors are blue, green, red and opacity.
    pub(crate) fn of_painting(painting: Painting, size: Size, cx: &mut App) -> Self {
        let (columns, rows) = (painting.columns() as u32, painting.rows() as u32);
        let pixels = RgbaImage::from_raw(columns, rows, painting.into_pixels())
            .expect("four bytes per pixel");
        Self {
            held: Rc::new(Held {
                image: Arc::new(RenderImage::new([ImageFrame::new(pixels)])),
                discarded: cx.default_global::<Discarded>().clone(),
            }),
            size,
        }
    }

    /// Returns something that draws this image stretched over `area`, in the frame's coordinates.
    ///
    /// The GPU stretches the image, which costs nothing per frame. A chart
    /// that zooms or pans can draw its last image this way until the next
    /// one is made.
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

/// Returns `color` as blue, green, red and opacity, the bytes of a color in an image for [`Frame::rasterized`].
///
/// # Examples
///
/// ```
/// use gpui_vis::raster::bgra;
///
/// assert_eq!(bgra(gpui::rgb(0x336699).into()), [0x99, 0x66, 0x33, 255]);
/// assert_eq!(bgra(gpui::white().opacity(0.5))[3], 128);
/// ```
pub fn bgra(color: Hsla) -> [u8; 4] {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    let color = Rgba::from(color);
    [byte(color.b), byte(color.g), byte(color.r), byte(color.a)]
}

/// Returns a [`Ramp`] of 256 colors that runs `color` from the first number of `domain` to the second.
///
/// `color` takes a number from 0 to 1, as the ramps of [`palette`](crate::palette) do.
///
/// # Examples
///
/// ```
/// use gpui_vis::{palette, raster::{bgra, ramp}};
///
/// let heat = ramp((0.0, 50.0), palette::magma);
/// assert_eq!(heat.color(0.0), bgra(palette::magma(0.0)));
/// assert_eq!(heat.color(50.0), bgra(palette::magma(1.0)));
/// ```
pub fn ramp(domain: (f32, f32), color: impl Fn(f64) -> Hsla) -> Ramp {
    Ramp::new(
        domain,
        (0..=255).map(|step| bgra(color(f64::from(step) / 255.0))),
    )
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn the_last_clone_to_go_discards_the_image(cx: &mut TestAppContext) {
        let size = Size::new(2.0, 2.0);
        let raster = cx.update(|cx| Raster::of_painting(Painting::new(2, 2), size, cx));
        let (image, clone) = (raster.image(), raster.clone());
        drop(raster);
        assert!(cx.update(|cx| Discarded::take(cx)).is_empty());
        drop(clone);
        assert_eq!(cx.update(|cx| Discarded::take(cx)), [image]);
        assert!(cx.update(|cx| Discarded::take(cx)).is_empty());
    }

    #[gpui::test]
    fn an_image_holds_the_pixels_of_its_painting(cx: &mut TestAppContext) {
        let mut painting = Painting::new(3, 1);
        painting.add_discs([((1.5, 0.5), bgra(gpui::rgb(0x336699).into()))], 1.0);
        let raster = cx.update(|cx| Raster::of_painting(painting, Size::new(3.0, 1.0), cx));
        let image = raster.image();
        assert_eq!(image.size(0).width.0, 3);
        assert_eq!(
            image.as_bytes(0).expect("one frame")[4..7],
            [0x99, 0x66, 0x33]
        );
    }
}
