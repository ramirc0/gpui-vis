//! What the benchmark pages share to stay smooth while a zoom or a pan lasts.
//!
//! A page with a million marks draws them as one image. Making that image
//! takes longer than a frame, so the page makes it off the main thread and
//! draws what it has in the meantime: the last image, stretched to where its
//! data now lies. While the view moves, the images are drafts, which reach
//! past the plot and have a quarter of the window's pixels. A view of cells
//! that has stopped gets a full image. A view of dots keeps its draft, so its
//! picture is the same moving and at rest. See [`Marks`]. [`Shown`] layers
//! the images.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Instant,
};

use gpui::{App, Context, Task, Window};
use gpui_vis::{
    Frame, Margin, Point, Raster, Rect,
    zoom::{Axes, PlaneZoom},
};

use crate::pace::logs;

/// How far a draft reaches past the plot on each side, as a share of the plot's size.
const DRAFT_MARGIN: f64 = 0.2;
/// The pixels of a draft per pixel of the window, along one axis.
///
/// A draft of a quarter of the pixels is built within a frame and costs a
/// third as much to take in. With sharp drafts of dots the laptop had 59 to
/// 67% of its gesture frames late, and with these 17 to 23%.
const DRAFT_SHARPNESS: f64 = 0.5;
/// How far the image of all the data may be magnified when marks have a fixed size. Past this,
/// a dense region reads as a slab of color where the true picture is separate marks.
pub const MOST_MAGNIFIED: f64 = 3.0;
/// How far a full image may be magnified and stay on top. Past this a draft of the view is sharper.
pub const MOST_GROWN: f64 = 2.0;
/// How far two zooms may differ, as a share, and count as one scale for marks of a fixed size.
const SAME_SCALE: f64 = 0.02;

/// What an image is made for: a zoom, a plot size, the window's pixels per unit, the marks, and a quality.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The zoom of the plot.
    pub zoom: PlaneZoom,
    /// The plot's width and height.
    pub size: (f64, f64),
    /// See `Frame::scale_factor`.
    pub scale_factor: f64,
    /// How the marks answer to a zoom, which decides how long the image stays true.
    pub marks: Marks,
    /// Whether the image is a draft, which reaches past the plot.
    ///
    /// A draft is made while the view moves. Its margin holds true marks for
    /// a pan or a zoom out.
    pub draft: bool,
}

impl View {
    /// Returns the area the image covers, in the plot's coordinates under [`View::zoom`].
    pub fn extent(&self) -> Rect {
        let margin = if self.draft { DRAFT_MARGIN } else { 0.0 };
        // In whole pixels, so that the image's pixels fall on the window's.
        let pixels = self.pixels_per_unit();
        let whole = |length: f64| (margin * length * pixels).round() / pixels;
        let (across, down) = (whole(self.size.0), whole(self.size.1));
        Rect::new(-across, -down, self.size.0 + across, self.size.1 + down)
    }

    /// Returns how many pixels of the image one unit of the plot spans.
    pub fn pixels_per_unit(&self) -> f64 {
        let sharpness = if self.draft { DRAFT_SHARPNESS } else { 1.0 };
        self.scale_factor * sharpness
    }

    /// Returns the image's number of columns and rows.
    pub fn pixels(&self) -> (usize, usize) {
        let pixels = |length: f64| (length * self.pixels_per_unit()).ceil() as usize;
        (
            pixels(self.extent().width()),
            pixels(self.extent().height()),
        )
    }

    /// Returns where `point` of the plot lies in the image, in pixels.
    pub fn in_pixels(&self, point: Point) -> Point {
        ((point - self.extent().origin()) * self.pixels_per_unit()).to_point()
    }

    /// Returns whether both views show the same part of the data at the same size.
    pub fn shows_what(&self, other: &Self) -> bool {
        (self.zoom, self.size, self.scale_factor) == (other.zoom, other.size, other.scale_factor)
    }

    /// Returns whether the image may be drawn, stretched, in a view under the zoom `now`.
    ///
    /// A full image of cells holds up to [`MOST_GROWN`] times magnified. A
    /// full image of dots holds within [`SAME_SCALE`] of its zoom. A draft
    /// holds at any zoom, because it is the newest image and the plot has
    /// nothing better until the next one lands. After a fast zoom out a
    /// draft of dots lies on the view as a rectangle of dots that are too
    /// small. Dropping it there showed bare plot between two drafts, which
    /// flickered.
    pub fn holds_under(&self, now: PlaneZoom) -> bool {
        let grown = [
            now.x.scale / self.zoom.x.scale,
            now.y.scale / self.zoom.y.scale,
        ];
        let holds = |grown: &f64| match (self.marks, self.draft) {
            (_, true) => true,
            (Marks::Scaling, false) => *grown <= MOST_GROWN,
            (Marks::Fixed, false) => (grown - 1.0).abs() <= SAME_SCALE,
        };
        grown.iter().all(holds)
    }

    /// Returns whether the image has fewer pixels than the window where both lie.
    fn is_coarse(&self) -> bool {
        self.pixels_per_unit() < self.scale_factor
    }

    /// Returns where this view's image lies in a plot of `size` under the zoom `now`.
    ///
    /// An image made for a plot of another size is taken to span the same data.
    pub fn carried_to(&self, now: PlaneZoom, size: (f64, f64)) -> Rect {
        let (extent, grown) = (self.extent(), (size.0 / self.size.0, size.1 / self.size.1));
        let moved = |x: f64, y: f64| now.apply(self.zoom.invert((x * grown.0, y * grown.1)));
        Rect::from_points(moved(extent.x0, extent.y0), moved(extent.x1, extent.y1))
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
    /// What the last finished build was for. The chart takes that build during the next frame,
    /// after `render` has asked for the next one, so `render` must know of it from here.
    landed: Option<View>,
    /// Whether what the images show has changed since the last build was started.
    outdated: bool,
    task: Option<Task<()>>,
    seen: Rc<Cell<Option<Plot>>>,
    built: Rc<RefCell<Option<B>>>,
}

impl<B> Default for Refining<B> {
    fn default() -> Self {
        Self {
            aimed_at: None,
            landed: None,
            outdated: false,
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

    /// Asks for a new image of the view as it is, because what the images show has changed.
    ///
    /// A page calls this when its marks change under a view that stands still, such as a new selection.
    pub fn outdate(&mut self) {
        self.outdated = true;
    }

    /// Returns the view to build next for `zoom`, given the view of the image the chart shows.
    ///
    /// A view that shows something else gets a draft. Once the draft of the
    /// current view is shown, the view has stopped. A draft of cells then
    /// gets its full image. A draft of dots stays, so the picture is the same
    /// moving and at rest. Returns `None` before the first frame and when
    /// the view has its last image.
    pub fn next(&self, zoom: PlaneZoom, marks: Marks, shown: Option<View>) -> Option<View> {
        let (size, scale_factor) = self.seen.get()?;
        let draft = View {
            zoom,
            size,
            scale_factor,
            marks,
            draft: true,
        };
        match self.landed.or(shown) {
            Some(shown) if !self.outdated && shown.shows_what(&draft) => {
                (marks == Marks::Scaling && shown.is_coarse()).then_some(View {
                    draft: false,
                    ..draft
                })
            }
            _ => Some(draft),
        }
    }

    /// Starts `build` on a background thread, unless `view` is being built or another build is under way.
    ///
    /// `field` finds this value in the page's view. When the build is done,
    /// the page is drawn again, and the build for the view of that moment can start.
    /// With `GALLERY_LOG` set, each build is logged with the time it took.
    pub fn aim<V: 'static>(
        &mut self,
        view: View,
        cx: &mut Context<V>,
        field: fn(&mut V) -> &mut Self,
        build: impl FnOnce() -> B + Send + 'static,
    ) {
        if self.task.is_some() || (self.aimed_at == Some(view) && !self.outdated) {
            return;
        }
        self.aimed_at = Some(view);
        self.outdated = false;
        self.task = Some(cx.spawn(async move |page, cx| {
            let timed = async move {
                let started = Instant::now();
                (build(), started.elapsed())
            };
            let (built, took) = cx.background_executor().spawn(timed).await;
            if logs() {
                let kind = if view.draft { "draft" } else { "full" };
                let took = took.as_secs_f64() * 1000.0;
                let (across, down) = (view.zoom.x.scale, view.zoom.y.scale);
                eprintln!("built {kind} at zoom {across:.2} by {down:.2} in {took:.1} ms");
            }
            page.update(cx, |page, cx| {
                let refining = field(page);
                refining.built.replace(Some(built));
                refining.landed = Some(view);
                refining.task = None;
                cx.notify();
            })
            .ok();
        }));
    }
}

/// What a page has to draw: its last full image, its last draft, and an image of all the data.
#[derive(Default)]
pub struct Shown {
    /// The last full image.
    full: Option<Image>,
    draft: Option<Image>,
    /// The first full image without zoom, which spans all the data.
    whole: Option<Raster>,
    /// The view of the image that came last, for [`Refining::next`].
    newest: Option<View>,
}

/// An image and the view it was made for.
struct Image {
    view: View,
    raster: Raster,
}

/// How a page's marks answer to a zoom, which decides how long an image stays true.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marks {
    /// Marks keep their size on screen, as dots do. An image is true only at
    /// the zoom it was made for: stretched, its dots are too large or too small.
    ///
    /// A view that has stopped keeps its draft, so the picture does not
    /// change at the stop. A full image there read as a shift from soft to
    /// sharp over the whole plot, because no older full image stays true
    /// through a zoom.
    Fixed,
    /// Marks grow with the zoom, as the cells of a heatmap do. A stretched
    /// image is true and only less sharp.
    ///
    /// A view that has stopped gets a full image. The last one stays on top
    /// while the view moves, so the change is confined to what a gesture
    /// brings into view.
    Scaling,
}

impl Shown {
    /// Sets the image of all the data, for a page that makes one of its own.
    pub fn over_all(&mut self, whole: Raster) {
        self.whole = Some(whole);
    }

    /// Returns whether no image has come yet.
    pub fn is_empty(&self) -> bool {
        self.newest.is_none()
    }

    /// Returns the view of the image that came last.
    pub fn newest(&self) -> Option<View> {
        self.newest
    }

    /// Takes in an image made for `view`.
    pub fn take(&mut self, view: View, raster: Raster) {
        self.newest = Some(view);
        if view.zoom == PlaneZoom::IDENTITY && !view.draft && self.whole.is_none() {
            self.whole = Some(raster.clone());
        }
        let image = Some(Image { view, raster });
        if view.draft {
            self.draft = image;
        } else {
            self.full = image;
        }
    }

    /// Returns whether an image shows what `view` shows.
    pub fn shows(&self, view: &View) -> bool {
        let mut images = [&self.full, &self.draft].into_iter().flatten();
        images.any(|image| image.view.shows_what(view))
    }

    /// Draws the images into `plot` under `zoom`, each where its data lies.
    ///
    /// An image is drawn while it holds, see [`View::holds_under`]. With
    /// [`Marks::Scaling`] the full image is on top, so a pan changes the
    /// sharpness only of the strips it brings into view. The draft shows
    /// where the full image does not reach. With [`Marks::Fixed`] the draft
    /// is on top, because it is the newer image. The image of all the data
    /// shows where neither reaches. No two overlap, so translucent marks keep
    /// their tone.
    pub fn draw(&self, plot: &mut Frame<'_>, zoom: PlaneZoom) {
        let Some(marks) = self.newest.map(|newest| newest.marks) else {
            return;
        };
        let size = (plot.width(), plot.height());
        let carried = |image: &Option<Image>| {
            let image = image
                .as_ref()
                .filter(|image| image.view.holds_under(zoom))?;
            Some((image.raster.clone(), image.view.carried_to(zoom, size)))
        };
        let (full, draft) = (carried(&self.full), carried(&self.draft));
        // Without a full image per stop, the only full image of dots is the first one.
        // On top, it would make the view at its zoom sharper than at every other.
        let mut layers: Vec<(Raster, Rect)> = if marks == Marks::Scaling {
            full.into_iter().chain(draft).collect()
        } else {
            draft.into_iter().chain(full).collect()
        };
        let most_magnified = match marks {
            Marks::Fixed => MOST_MAGNIFIED,
            Marks::Scaling => f64::INFINITY,
        };
        let magnified = zoom.x.scale.max(zoom.y.scale);
        if let Some(whole) = self.whole.as_ref().filter(|_| magnified <= most_magnified) {
            let all = Rect::from_points(zoom.apply((0.0, 0.0)), zoom.apply(size));
            layers.push((whole.clone(), all));
        }
        draw_layers(plot, Rect::new(0.0, 0.0, size.0, size.1), &layers);
    }
}

/// Draws the first of `layers` inside `area` of `plot`, and the others in what it leaves bare there.
///
/// Each layer is an image and the rectangle it is stretched over, in the plot's coordinates.
fn draw_layers(plot: &mut Frame<'_>, area: Rect, layers: &[(Raster, Rect)]) {
    let Some(((raster, over), below)) = layers.split_first() else {
        return;
    };
    let margin = Margin {
        top: area.y0,
        right: plot.width() - area.x1,
        bottom: plot.height() - area.y1,
        left: area.x0,
    };
    let mut part = plot.inset(margin);
    part.clipped()
        .draw(raster.stretched_over(*over - area.origin().to_vec2()));
    for strip in bare(area, *over) {
        draw_layers(plot, strip, below);
    }
}

/// A page's zoom listener, shared by the plot and the strips over its axes.
pub type OnZoom = Rc<dyn Fn(&PlaneZoom, &mut Window, &mut App)>;

/// Reports zoom steps over a chart whose plot lies `margin` inside `frame`.
///
/// A step over the plot acts on both axes. A step over the strip below the
/// plot, where the bottom axis is drawn, acts on x alone, and one over the
/// strip left of it on y alone.
pub fn on_zoom_by_axis(frame: &mut Frame<'_>, margin: Margin, zoom: PlaneZoom, listener: &OnZoom) {
    let (width, height) = (frame.width(), frame.height());
    let below = Margin {
        top: height - margin.bottom,
        bottom: 0.0,
        ..margin
    };
    let beside = Margin {
        right: width - margin.left,
        left: 0.0,
        ..margin
    };
    for (area, axes) in [(margin, Axes::Both), (below, Axes::X), (beside, Axes::Y)] {
        let listener = listener.clone();
        frame
            .inset(area)
            .on_zoom_along(zoom, axes, move |next, window, cx| {
                listener(next, window, cx)
            });
    }
}

/// Returns the parts of `area` that `covered` leaves bare, as up to four rectangles.
pub fn bare(area: Rect, covered: Rect) -> Vec<Rect> {
    let covered = covered.intersect(area);
    if covered.area() <= 0.0 {
        return vec![area];
    }
    let strips = [
        Rect::new(area.x0, area.y0, area.x1, covered.y0),
        Rect::new(area.x0, covered.y1, area.x1, area.y1),
        Rect::new(area.x0, covered.y0, covered.x0, covered.y1),
        Rect::new(covered.x1, covered.y0, area.x1, covered.y1),
    ];
    strips
        .into_iter()
        .filter(|strip| strip.area() > 0.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use gpui_vis::zoom::AxisZoom;

    use super::*;

    fn view(zoom: PlaneZoom, draft: bool) -> View {
        View {
            zoom,
            size: (800.0, 400.0),
            scale_factor: 2.0,
            marks: Marks::Scaling,
            draft,
        }
    }

    fn of_dots(view: View) -> View {
        View {
            marks: Marks::Fixed,
            ..view
        }
    }

    const CLOSER: PlaneZoom = PlaneZoom {
        x: AxisZoom {
            scale: 2.0,
            shift: -100.0,
        },
        y: AxisZoom {
            scale: 2.0,
            shift: 10.0,
        },
    };

    #[test]
    fn a_full_image_covers_the_plot_at_the_windows_pixels() {
        let full = view(PlaneZoom::IDENTITY, false);
        assert_eq!(full.extent(), Rect::new(0.0, 0.0, 800.0, 400.0));
        assert_eq!(full.pixels(), (1600, 800));
        assert_eq!(
            full.in_pixels(Point::new(10.0, 20.0)),
            Point::new(20.0, 40.0)
        );
    }

    #[test]
    fn a_draft_reaches_past_the_plot_with_fewer_pixels() {
        let draft = view(PlaneZoom::IDENTITY, true);
        assert_eq!(draft.extent(), Rect::new(-160.0, -80.0, 960.0, 480.0));
        assert_eq!(draft.pixels(), (1120, 560));
        assert_eq!(draft.in_pixels(Point::new(-160.0, -80.0)), Point::ZERO);
        assert_eq!(
            draft.in_pixels(Point::new(0.0, 0.0)),
            Point::new(160.0, 80.0)
        );
    }

    #[test]
    fn a_view_that_stands_still_is_built_again_once_it_is_outdated() {
        let mut refining = Refining::<()>::default();
        refining.seen().set(Some(((800.0, 400.0), 2.0)));
        let shown = of_dots(view(CLOSER, true));
        assert_eq!(refining.next(CLOSER, Marks::Fixed, Some(shown)), None);
        refining.outdate();
        assert_eq!(
            refining.next(CLOSER, Marks::Fixed, Some(shown)),
            Some(shown)
        );
    }

    #[test]
    fn a_draft_starts_on_a_whole_pixel() {
        // A fifth of 803 units is 160.6 pixels of a draft, which no image can start at.
        let odd = View {
            size: (803.0, 400.0),
            ..view(PlaneZoom::IDENTITY, true)
        };
        assert_eq!(odd.in_pixels(Point::ZERO).x, 161.0);
        assert_eq!(of_dots(odd).pixels(), odd.pixels());
    }

    #[test]
    fn an_image_stays_put_under_its_own_zoom_and_moves_with_another() {
        let size = (800.0, 400.0);
        let full = view(PlaneZoom::IDENTITY, false);
        assert_eq!(full.carried_to(PlaneZoom::IDENTITY, size), full.extent());
        let closer = full.carried_to(CLOSER, size);
        assert_eq!(closer, Rect::new(-100.0, 10.0, 1500.0, 810.0));
        // In a plot twice as wide, the image spans the same data.
        let wider = full.carried_to(PlaneZoom::IDENTITY, (1600.0, 400.0));
        assert_eq!(wider, Rect::new(0.0, 0.0, 1600.0, 400.0));

        let same = view(CLOSER, true).carried_to(CLOSER, size);
        let corners = [same.x0, same.y0, same.x1, same.y1];
        let pairs = corners.iter().zip([-160.0, -80.0, 960.0, 480.0]);
        assert!(
            pairs
                .into_iter()
                .all(|(corner, expected)| (corner - expected).abs() < 1e-9)
        );
    }

    #[test]
    fn a_moving_view_gets_drafts_and_a_stopped_one_its_full_image() {
        let refining = Refining::<()>::default();
        assert_eq!(refining.next(CLOSER, Marks::Scaling, None), None);
        refining.seen().set(Some(((800.0, 400.0), 2.0)));

        let (draft, full) = (view(CLOSER, true), view(CLOSER, false));
        assert_eq!(refining.next(CLOSER, Marks::Scaling, None), Some(draft));
        let elsewhere = view(PlaneZoom::IDENTITY, false);
        assert_eq!(
            refining.next(CLOSER, Marks::Scaling, Some(elsewhere)),
            Some(draft)
        );
        assert_eq!(
            refining.next(CLOSER, Marks::Scaling, Some(draft)),
            Some(full)
        );
        assert_eq!(refining.next(CLOSER, Marks::Scaling, Some(full)), None);
    }

    #[test]
    fn a_draft_holds_at_any_zoom_until_the_next_one_lands() {
        let out = |scale: f64| PlaneZoom {
            x: AxisZoom { scale, shift: 0.0 },
            y: AxisZoom { scale, shift: 0.0 },
        };
        // A fast zoom out leaves a draft's margin before the next draft lands.
        // Dropping it then showed bare plot for a frame or two, which flickered.
        for draft in [view(out(14.5), true), of_dots(view(out(14.5), true))] {
            assert!(draft.holds_under(out(40.0)));
            assert!(draft.holds_under(out(11.6)));
            assert!(draft.holds_under(out(2.4)));
        }
    }

    #[test]
    fn a_full_image_holds_near_its_zoom_for_dots_and_up_to_twice_it_for_cells() {
        let at = |scale: f64| PlaneZoom {
            x: AxisZoom { scale, shift: 0.0 },
            y: AxisZoom { scale, shift: 0.0 },
        };
        let (cells, dots) = (view(at(2.0), false), of_dots(view(at(2.0), false)));
        assert!(dots.holds_under(at(2.03)) && !dots.holds_under(at(2.1)));
        assert!(cells.holds_under(at(3.9)) && !cells.holds_under(at(4.1)));
        assert!(cells.holds_under(at(0.5)));
    }

    #[test]
    fn a_stopped_view_of_dots_keeps_its_draft() {
        let refining = Refining::<()>::default();
        refining.seen().set(Some(((800.0, 400.0), 2.0)));
        let draft = of_dots(view(CLOSER, true));
        assert_eq!(refining.next(CLOSER, Marks::Fixed, None), Some(draft));
        assert_eq!(refining.next(CLOSER, Marks::Fixed, Some(draft)), None);
    }

    #[test]
    fn a_draft_that_has_landed_counts_before_the_chart_has_taken_it() {
        let mut refining = Refining::<()>::default();
        refining.seen().set(Some(((800.0, 400.0), 2.0)));
        let (draft, full) = (view(CLOSER, true), view(CLOSER, false));
        let elsewhere = view(PlaneZoom::IDENTITY, false);
        refining.landed = Some(draft);
        assert_eq!(
            refining.next(CLOSER, Marks::Scaling, Some(elsewhere)),
            Some(full)
        );
        refining.landed = Some(full);
        assert_eq!(refining.next(CLOSER, Marks::Scaling, Some(elsewhere)), None);
    }

    #[test]
    fn the_bare_parts_and_the_covered_one_make_up_the_area() {
        let area = Rect::new(0.0, 0.0, 800.0, 400.0);
        let covered = Rect::new(100.0, -50.0, 600.0, 300.0);
        let strips = bare(area, covered);
        assert_eq!(
            strips,
            [
                Rect::new(0.0, 300.0, 800.0, 400.0),
                Rect::new(0.0, 0.0, 100.0, 300.0),
                Rect::new(600.0, 0.0, 800.0, 300.0),
            ]
        );
        let bare_area: f64 = strips.iter().map(Rect::area).sum();
        assert_eq!(bare_area + 500.0 * 300.0, 800.0 * 400.0);
    }

    #[test]
    fn an_area_away_from_the_origin_keeps_its_place() {
        let area = Rect::new(600.0, 0.0, 800.0, 300.0);
        let strips = bare(area, Rect::new(500.0, 100.0, 700.0, 500.0));
        assert_eq!(
            strips,
            [
                Rect::new(600.0, 0.0, 800.0, 100.0),
                Rect::new(700.0, 100.0, 800.0, 300.0),
            ]
        );
    }

    #[test]
    fn an_area_that_is_covered_has_no_bare_part_and_one_that_is_missed_is_all_bare() {
        let area = Rect::new(0.0, 0.0, 800.0, 400.0);
        assert_eq!(bare(area, Rect::new(-10.0, -10.0, 900.0, 500.0)), []);
        assert_eq!(bare(area, Rect::new(900.0, 0.0, 1200.0, 400.0)), [area]);
    }
}
