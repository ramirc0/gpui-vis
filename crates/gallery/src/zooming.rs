//! What the benchmark pages share to stay smooth while a zoom or a pan lasts.
//!
//! A page with a million marks draws them as one image. Making that image
//! takes longer than a frame, so the page makes it off the main thread and
//! draws what it has in the meantime: the last image, stretched to where its
//! data now lies, over an image of all the data for the parts the last one
//! does not reach.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{Context, Task};
use gpui_vis::{Rect, zoom::Transform};

/// What an image is made for: a zoom, a plot size, and the window's pixels per unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The zoom of the plot.
    pub zoom: Transform,
    /// The plot's width and height.
    pub size: (f64, f64),
    /// See `Frame::scale_factor`.
    pub scale_factor: f64,
}

impl View {
    /// Returns the image's number of pixels along one side of `length`.
    pub fn pixels(&self, length: f64) -> usize {
        (length * self.scale_factor).ceil() as usize
    }
}

/// A plot's size and the window's pixels per unit, as the chart's closure last saw them.
pub type Plot = ((f64, f64), f64);

/// Images of a moving view, made off the main thread, one at a time.
///
/// `B` is what a build returns. The chart's closure reports the plot it drew
/// into with [`Refining::seen`] and takes a finished build from
/// [`Refining::built`]. The view asks for the next build in `render`.
pub struct Refining<B> {
    /// What the last build was started for.
    aimed_at: Option<View>,
    task: Option<Task<()>>,
    seen: Rc<Cell<Option<Plot>>>,
    built: Rc<RefCell<Option<B>>>,
}

impl<B> Default for Refining<B> {
    fn default() -> Self {
        Self {
            aimed_at: None,
            task: None,
            seen: Rc::default(),
            built: Rc::default(),
        }
    }
}

impl<B: Send + 'static> Refining<B> {
    /// Returns where the chart's closure writes the plot's size and scale factor on each frame.
    pub fn seen(&self) -> Rc<Cell<Option<Plot>>> {
        self.seen.clone()
    }

    /// Returns where a finished build waits for the chart's closure to take it.
    pub fn built(&self) -> Rc<RefCell<Option<B>>> {
        self.built.clone()
    }

    /// Returns `zoom` with the plot of the last frame, or `None` before the first frame.
    pub fn view(&self, zoom: Transform) -> Option<View> {
        let (size, scale_factor) = self.seen.get()?;
        Some(View {
            zoom,
            size,
            scale_factor,
        })
    }

    /// Starts `build` on a background thread, unless `view` is drawn, is being built, or a build is under way.
    ///
    /// `drawn` is the view of the image the chart shows. `field` finds this
    /// value in the page's view. When the build is done, the page is drawn
    /// again, and a build for the view of that moment can start.
    pub fn aim<V: 'static>(
        &mut self,
        view: View,
        drawn: Option<View>,
        cx: &mut Context<V>,
        field: fn(&mut V) -> &mut Self,
        build: impl FnOnce() -> B + Send + 'static,
    ) {
        if self.task.is_some() || drawn == Some(view) || self.aimed_at == Some(view) {
            return;
        }
        self.aimed_at = Some(view);
        self.task = Some(cx.spawn(async move |page, cx| {
            let built = cx.background_executor().spawn(async move { build() }).await;
            page.update(cx, |page, cx| {
                let refining = field(page);
                refining.built.replace(Some(built));
                refining.task = None;
                cx.notify();
            })
            .ok();
        }));
    }
}

/// Returns where an image that filled the plot under the zoom `made` lies under the zoom `now`.
///
/// `size` is the plot's size now. An image made for another size is taken to have filled that plot too.
pub fn carried(made: Transform, now: Transform, size: (f64, f64)) -> Rect {
    let moved = |corner: (f64, f64)| now.apply(made.invert(corner));
    Rect::from_points(moved((0.0, 0.0)), moved(size))
}

/// Returns the parts of a plot of `size` that `covered` leaves bare, as up to four rectangles.
pub fn bare(size: (f64, f64), covered: Rect) -> Vec<Rect> {
    let plot = Rect::new(0.0, 0.0, size.0, size.1);
    let covered = covered.intersect(plot);
    if covered.area() <= 0.0 {
        return vec![plot];
    }
    let strips = [
        Rect::new(0.0, 0.0, size.0, covered.y0),
        Rect::new(0.0, covered.y1, size.0, size.1),
        Rect::new(0.0, covered.y0, covered.x0, covered.y1),
        Rect::new(covered.x1, covered.y0, size.0, covered.y1),
    ];
    strips
        .into_iter()
        .filter(|strip| strip.area() > 0.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_stays_put_under_its_own_zoom() {
        let zoom = Transform {
            scale: 3.0,
            x: -40.0,
            y: 25.0,
        };
        let same = carried(zoom, zoom, (800.0, 400.0));
        let corners = [same.x0, same.y0, same.x1, same.y1];
        let expected = [0.0, 0.0, 800.0, 400.0];
        let pairs = corners.iter().zip(expected);
        assert!(
            pairs
                .into_iter()
                .all(|(corner, expected)| (corner - expected).abs() < 1e-9)
        );
    }

    #[test]
    fn an_image_grows_and_shifts_with_the_zoom_that_follows() {
        let made = Transform::IDENTITY;
        let now = Transform {
            scale: 2.0,
            x: -100.0,
            y: 10.0,
        };
        let moved = carried(made, now, (800.0, 400.0));
        assert_eq!(moved, Rect::new(-100.0, 10.0, 1500.0, 810.0));
    }

    #[test]
    fn the_bare_parts_and_the_covered_one_make_up_the_plot() {
        let size = (800.0, 400.0);
        let covered = Rect::new(100.0, -50.0, 600.0, 300.0);
        let strips = bare(size, covered);
        assert_eq!(
            strips,
            [
                Rect::new(0.0, 300.0, 800.0, 400.0),
                Rect::new(0.0, 0.0, 100.0, 300.0),
                Rect::new(600.0, 0.0, 800.0, 300.0),
            ]
        );
        let area: f64 = strips.iter().map(Rect::area).sum();
        assert_eq!(area + 500.0 * 300.0, 800.0 * 400.0);
    }

    #[test]
    fn a_plot_that_is_covered_has_no_bare_part_and_one_that_is_missed_is_all_bare() {
        assert_eq!(
            bare((800.0, 400.0), Rect::new(-10.0, -10.0, 900.0, 500.0)),
            []
        );
        let missed = bare((800.0, 400.0), Rect::new(900.0, 0.0, 1200.0, 400.0));
        assert_eq!(missed, [Rect::new(0.0, 0.0, 800.0, 400.0)]);
    }
}
