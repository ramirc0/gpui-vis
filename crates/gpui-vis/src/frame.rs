//! The drawing surface a chart hands to its closure.

use std::{
    any::Any,
    cell::{Cell, RefCell},
    collections::HashMap,
    panic::Location,
    rc::Rc,
};

use gpui::{
    AnyElement, App, AppContext as _, Background, Bounds, ContentMask, Corners, CursorStyle,
    FillOptions, FillRule, FontStyle, Global, Hsla, IntoElement, PathBuilder, PathStyle, Pixels,
    ShapedLine, SharedString, SvgTextFont, TextAlign, TextRun, TransformationMatrix, Window, point,
    px, size,
};
use kurbo::{
    Affine, BezPath, ParamCurve, PathEl, Point, Rect, RoundedRectRadii, Shape, Size, Vec2,
};

use crate::{
    Drag, Stroke, Theme,
    gesture::{Listener, Listeners, Wheel},
    path_cache::{Outline, PathCache},
    raster::{Cells, Painting, Ramp, Raster, Scratch, bgra},
};

/// The outlines a chart keeps between frames. A path that GPUI cannot build is kept as `None`.
pub(crate) type Outlines = PathCache<Option<gpui::Path>>;

/// The values a chart keeps between frames for [`Frame::kept`], each under its call site with the key it was made for.
pub(crate) type KeptValues = Rc<RefCell<HashMap<&'static Location<'static>, Box<dyn Any>>>>;

/// The largest distance, in pixels, between a curved shape and the path that stands in for it.
const CURVE_TOLERANCE: f64 = 0.1;

/// Whether GPUI's SVG renderer has loaded the system fonts.
///
/// The renderer loads them on its first `<text>`, which can take seconds. The
/// first turned label starts that on a background thread. No turned label is
/// drawn until it ends.
struct SvgFonts {
    loaded: bool,
}

impl Global for SvgFonts {}

/// Space kept free around a plot area, for axes and titles.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{Margin, chart};
///
/// let element = chart(|frame| {
///     let margin = Margin { bottom: 36.0, left: 48.0, ..Margin::default() };
///     let (width, height) = (frame.width(), frame.height());
///     let plot = frame.inset(margin);
///     assert_eq!((plot.width(), plot.height()), (width - 48.0, height - 36.0));
/// });
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Margin {
    /// Space above the plot area.
    pub top: f64,
    /// Space right of the plot area.
    pub right: f64,
    /// Space below the plot area.
    pub bottom: f64,
    /// Space left of the plot area.
    pub left: f64,
}

/// Something that draws itself into a [`Frame`], such as an axis or a label.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{Draw, Frame, Line, Point, chart};
///
/// struct Crosshair(Point);
///
/// impl Draw for Crosshair {
///     fn draw(self, frame: &mut Frame<'_>) {
///         let Point { x, y } = self.0;
///         let (color, width, height) = (frame.theme().axis, frame.width(), frame.height());
///         frame.stroke(Line::new((x, 0.0), (x, height)), color);
///         frame.stroke(Line::new((0.0, y), (width, y)), color);
///     }
/// }
///
/// let element = chart(|frame| {
///     if let Some(pointer) = frame.pointer() {
///         frame.draw(Crosshair(pointer));
///     }
/// });
/// ```
pub trait Draw {
    /// Draws into `frame`, in the frame's coordinates.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Circle, Draw, Frame, chart};
    ///
    /// struct Dot;
    ///
    /// impl Draw for Dot {
    ///     fn draw(self, frame: &mut Frame<'_>) {
    ///         frame.fill(Circle::new(frame.center(), 4.0), gpui::red());
    ///     }
    /// }
    ///
    /// let element = chart(|frame| frame.draw(Dot));
    /// ```
    fn draw(self, frame: &mut Frame<'_>);
}

/// A rectangle to draw in, with its origin at the top left and y growing downward.
///
/// A chart passes its whole area as the first frame. [`Frame::inset`] carves out
/// a plot area with its own origin, so scales can run from `0` to the frame's size.
///
/// # Examples
///
/// ```no_run
/// use gpui_vis::{Margin, Rect, chart};
///
/// let element = chart(|frame| {
///     let mut plot = frame.inset(Margin { top: 8.0, right: 8.0, bottom: 8.0, left: 8.0 });
///     let area = Rect::new(0.0, 0.0, plot.width(), plot.height());
///     plot.fill(area, gpui::white());
/// });
/// ```
pub struct Frame<'a> {
    window: &'a mut Window,
    cx: &'a mut App,
    recording: &'a mut Recording,
    /// From this frame's coordinates to the chart's.
    offset: Vec2,
    /// The frame's rectangle in its own coordinates. It starts at the origin unless the frame is translated.
    area: Rect,
    /// The rectangle that drawing is cut to, in the chart's coordinates.
    clip: Option<Rect>,
}

impl<'a> Frame<'a> {
    pub(crate) fn new(
        window: &'a mut Window,
        cx: &'a mut App,
        recording: &'a mut Recording,
        size: Size,
    ) -> Self {
        Self {
            window,
            cx,
            recording,
            offset: Vec2::ZERO,
            area: size.to_rect(),
            clip: None,
        }
    }

    /// Returns the frame's width in pixels.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Rect, chart};
    ///
    /// let element = chart(|frame| {
    ///     let left_half = Rect::new(0.0, 0.0, frame.width() / 2.0, frame.height());
    ///     frame.fill(left_half, gpui::blue());
    /// });
    /// ```
    pub fn width(&self) -> f64 {
        self.area.width()
    }

    /// Returns the frame's height in pixels.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Line, chart};
    ///
    /// let element = chart(|frame| {
    ///     let baseline = Line::new((0.0, frame.height()), (frame.width(), frame.height()));
    ///     frame.stroke(baseline, gpui::black());
    /// });
    /// ```
    pub fn height(&self) -> f64 {
        self.area.height()
    }

    /// Returns the frame's middle point.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Circle, chart};
    ///
    /// let element = chart(|frame| {
    ///     let radius = frame.width().min(frame.height()) / 2.0;
    ///     frame.fill(Circle::new(frame.center(), radius), gpui::green());
    /// });
    /// ```
    pub fn center(&self) -> Point {
        self.area.center()
    }

    /// Returns the range for a horizontal scale: from the left edge to the
    /// right one, which is from `0` to the width unless the frame is translated.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{axis, chart, scale};
    ///
    /// let element = chart(|frame| {
    ///     let x = scale::Linear::new([0.0, 10.0], frame.x_range());
    ///     frame.draw(axis::top(&x));
    /// });
    /// ```
    pub fn x_range(&self) -> (f64, f64) {
        (self.area.x0, self.area.x1)
    }

    /// Returns the range for a vertical scale: from the bottom edge to the top
    /// one, so larger values sit higher. That is from the height to `0`
    /// unless the frame is translated.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{chart, scale};
    ///
    /// let element = chart(|frame| {
    ///     let y = scale::Linear::new([0.0, 10.0], frame.y_range());
    ///     assert!(y.at(10.0) < y.at(0.0));
    /// });
    /// ```
    pub fn y_range(&self) -> (f64, f64) {
        (self.area.y1, self.area.y0)
    }

    /// Returns the frame that remains inside `margin`, with its own origin.
    ///
    /// This frame is borrowed until the returned one is dropped.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Margin, axis, chart, scale};
    ///
    /// let element = chart(|frame| {
    ///     let margin = Margin { top: 16.0, right: 16.0, bottom: 36.0, left: 48.0 };
    ///     let mut plot = frame.inset(margin);
    ///     let x = scale::Linear::new([0.0, 1.0], plot.x_range());
    ///     plot.draw(axis::bottom(&x));
    /// });
    /// ```
    pub fn inset(&mut self, margin: Margin) -> Frame<'_> {
        Frame {
            window: self.window,
            cx: self.cx,
            recording: self.recording,
            offset: self.offset + self.area.origin().to_vec2() + Vec2::new(margin.left, margin.top),
            area: Size::new(
                (self.area.width() - margin.left - margin.right).max(0.0),
                (self.area.height() - margin.top - margin.bottom).max(0.0),
            )
            .to_rect(),
            clip: self.clip,
        }
    }

    /// Returns this frame again with its origin moved to `origin`.
    ///
    /// Shapes built about the origin, such as a [`Sector`](crate::shape::Sector)
    /// or a point from [`polar`](crate::shape::polar), then need no offset. The frame
    /// covers the same rectangle, so its ranges start below zero. This frame
    /// is borrowed until the returned one is dropped.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{chart, shape};
    ///
    /// let element = chart(|frame| {
    ///     let radius = frame.width().min(frame.height()) / 2.0;
    ///     let mut donut = frame.translated(frame.center());
    ///     for slice in shape::Pie::new().slices([3.0, 2.0, 1.0]) {
    ///         let color = donut.theme().palette[slice.index];
    ///         donut.fill(slice.sector(radius * 0.6, radius).path(), color);
    ///     }
    /// });
    /// ```
    pub fn translated(&mut self, origin: impl Into<Point>) -> Frame<'_> {
        let origin = origin.into().to_vec2();
        Frame {
            window: self.window,
            cx: self.cx,
            recording: self.recording,
            offset: self.offset + origin,
            area: self.area - origin,
            clip: self.clip,
        }
    }

    /// Returns this frame again, cut off at its edges: nothing drawn through the
    /// returned frame shows outside it.
    ///
    /// Use it for marks that can leave the plot area, such as a line under a
    /// zoomed scale. Axes draw outside the frame, so they go through the
    /// unclipped one. This frame is borrowed until the returned one is dropped.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Curve, Margin, axis, chart, scale, shape};
    ///
    /// let element = chart(|frame| {
    ///     let mut plot = frame.inset(Margin { bottom: 30.0, left: 40.0, ..Margin::default() });
    ///     let x = scale::Linear::new([2.0, 3.0], plot.x_range());
    ///     let y = scale::Linear::new([0.0, 25.0], plot.y_range());
    ///     let squares = (0..=5).map(|n| (x.at(f64::from(n)), y.at(f64::from(n * n))));
    ///     plot.clipped().stroke(shape::line(squares, Curve::Linear), gpui::blue());
    ///     plot.draw(axis::bottom(&x));
    /// });
    /// ```
    pub fn clipped(&mut self) -> Frame<'_> {
        let area = self.area + self.offset;
        Frame {
            window: self.window,
            cx: self.cx,
            recording: self.recording,
            offset: self.offset,
            area: self.area,
            clip: Some(self.clip.map_or(area, |clip| clip.intersect(area))),
        }
    }

    /// Returns the chart's theme.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Circle, chart};
    ///
    /// let element = chart(|frame| {
    ///     let color = frame.theme().palette[0];
    ///     frame.fill(Circle::new(frame.center(), 6.0), color);
    /// });
    /// ```
    pub fn theme(&self) -> &Theme {
        &self.recording.theme
    }

    /// Fills `shape`.
    ///
    /// Shapes with a non-finite coordinate are skipped. Rectangles, rounded
    /// rectangles and circles land on whole device pixels. GPUI draws those
    /// three as quads, which stay cheap by the ten thousand. Any other shape
    /// is a path, and many small paths paint faster as one
    /// [`shape::merged`](gpui_vis_layout::shape::merged) path.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Circle, Rect, chart};
    ///
    /// let element = chart(|frame| {
    ///     frame.fill(Rect::new(10.0, 10.0, 60.0, 40.0), gpui::blue());
    ///     frame.fill(Circle::new((100.0, 25.0), 15.0), gpui::red().opacity(0.5));
    /// });
    /// ```
    pub fn fill(&mut self, shape: impl Shape, fill: impl Into<Background>) {
        let background = fill.into();
        if let Some(circle) = shape.as_circle() {
            let side = 2.0 * circle.radius;
            let square = Rect::from_center_size(circle.center, (side, side));
            let radii = RoundedRectRadii::from_single_radius(circle.radius);
            self.quad(square, radii, background);
        } else if let Some(rect) = shape.as_rect() {
            self.quad(rect, RoundedRectRadii::from_single_radius(0.0), background);
        } else if let Some(rounded) = shape.as_rounded_rect() {
            self.quad(rounded.rect(), rounded.radii(), background);
        } else {
            let path = shape.into_path(CURVE_TOLERANCE);
            if path.is_finite() && !path.is_empty() {
                self.record(Item::Fill {
                    path,
                    offset: self.offset,
                    background,
                });
            }
        }
    }

    /// Returns how many pixels of the window one unit of this frame spans, such as 2 on a HiDPI screen.
    ///
    /// A chart that makes its own pixels for [`Frame::rasterized`] sizes them by it.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{chart, raster::Painting};
    ///
    /// let element = chart(|frame| {
    ///     let scale = frame.scale_factor();
    ///     let side = |length: f64| (length * scale).ceil() as usize;
    ///     let painting = Painting::new(side(frame.width()), side(frame.height()));
    ///     let raster = frame.rasterized(painting);
    ///     frame.draw(&raster);
    /// });
    /// ```
    pub fn scale_factor(&self) -> f64 {
        f64::from(self.window.scale_factor())
    }

    /// Returns `painting` as an image that covers this frame when drawn.
    ///
    /// The painting's colors are blue, green, red and opacity, as
    /// [`raster::bgra`](crate::raster::bgra) gives them. It is sharpest with
    /// the frame's size times [`Frame::scale_factor`] in pixels. A painting
    /// may be made on another thread, so a chart with millions of marks can
    /// keep drawing its last image while the next one is made.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{chart, raster::{Coverage, bgra}};
    ///
    /// let element = chart(|frame| {
    ///     let scale = frame.scale_factor();
    ///     let (columns, rows) = ((frame.width() * scale) as usize, (frame.height() * scale) as usize);
    ///     let mut coverage = Coverage::new(columns, rows);
    ///     coverage.add_discs([(20.0 * scale, 30.0 * scale)], 3.0 * scale);
    ///     let raster = frame.rasterized(coverage.painted(bgra(gpui::blue())));
    ///     frame.draw(&raster);
    /// });
    /// ```
    pub fn rasterized(&mut self, painting: Painting) -> Raster {
        Raster::of_painting(painting, self.area.size(), self.cx)
    }

    /// Returns an image of a disc of `radius` about each center, filled with `fill`.
    ///
    /// The image is as large as this frame and as fine as the window's
    /// pixels. Nothing is drawn yet: pass the result to [`Frame::draw`], on
    /// this frame and on later ones. Making the image takes time in step with
    /// the number of centers. Drawing it takes the same time for a hundred
    /// dots as for a million, which no other way of drawing dots does.
    ///
    /// Where discs overlap, a translucent `fill` darkens as overlapping
    /// circles would. Each center moves to the middle of its pixel. A center
    /// that is not finite is skipped, and discs end at the frame's edge.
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
    ///     let centers = [(40.0, 30.0), (42.0, 31.0), (120.0, 80.0)];
    ///     let raster = kept
    ///         .borrow_mut()
    ///         .get_or_insert_with(|| frame.rasterized_dots(centers, 3.0, gpui::blue().opacity(0.6)))
    ///         .clone();
    ///     frame.draw(&raster);
    /// });
    /// ```
    pub fn rasterized_dots(
        &mut self,
        centers: impl IntoIterator<Item = impl Into<Point>>,
        radius: f64,
        fill: Hsla,
    ) -> Raster {
        let scale = f64::from(self.window.scale_factor());
        let (origin, size) = (self.area.origin(), self.area.size());
        let cells = |length: f64| {
            if length.is_finite() {
                (length * scale).ceil() as usize
            } else {
                0
            }
        };
        let mut coverage = std::mem::take(&mut self.cx.default_global::<Scratch>().0);
        coverage.reset(cells(size.width), cells(size.height));
        let in_cells = |center: Point| ((center - origin) * scale).to_point();
        let centers = centers.into_iter().map(|center| in_cells(center.into()));
        coverage.add_discs(centers, radius * scale);
        let raster = self.rasterized(coverage.painted(bgra(fill)));
        self.cx.set_global(Scratch(coverage));
        raster
    }

    /// Returns an image of a disc of `radius` about each center, each in its own color.
    ///
    /// The discs are painted in the order given, a later one over an earlier
    /// one, as dots drawn one by one are. Otherwise the image is that of
    /// [`Frame::rasterized_dots`]: as large as this frame, as fine as the
    /// window's pixels, and no slower to draw for more dots.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::RefCell, rc::Rc};
    ///
    /// use gpui_vis::{Raster, chart, palette, stats::Density2d};
    ///
    /// let points: Vec<(f64, f64)> = (0..100_000)
    ///     .map(|step| (f64::from(step % 311), f64::from(step % 197)))
    ///     .collect();
    /// let density = Density2d::new(points.iter().copied(), 256).expect("points with spread");
    /// let kept: Rc<RefCell<Option<Raster>>> = Rc::default();
    /// let element = chart(move |frame| {
    ///     let dots = points.iter().map(|point| (*point, palette::viridis(1e4 * density.at(*point))));
    ///     let raster = kept
    ///         .borrow_mut()
    ///         .get_or_insert_with(|| frame.rasterized_colored_dots(dots, 1.5))
    ///         .clone();
    ///     frame.draw(&raster);
    /// });
    /// ```
    pub fn rasterized_colored_dots(
        &mut self,
        dots: impl IntoIterator<Item = (impl Into<Point>, Hsla)>,
        radius: f64,
    ) -> Raster {
        let scale = f64::from(self.window.scale_factor());
        let (origin, size) = (self.area.origin(), self.area.size());
        let pixels = |length: f64| {
            if length.is_finite() {
                (length * scale).ceil() as usize
            } else {
                0
            }
        };
        let mut painting = Painting::new(pixels(size.width), pixels(size.height));
        let in_pixels = |center: Point| ((center - origin) * scale).to_point();
        let dots = dots
            .into_iter()
            .map(|(center, color)| (in_pixels(center.into()), bgra(color)));
        painting.add_discs(dots, radius * scale);
        self.rasterized(painting)
    }

    /// Returns an image of `cells`, colored by `ramp`, stretched over `over`, a rectangle in this frame's coordinates.
    ///
    /// The image is as large as this frame and as fine as the window's
    /// pixels, as with [`Frame::rasterized_dots`]. The top row of `cells` is
    /// at the top of `over`. Where cells are smaller than a pixel, the pixel
    /// shows their mean, or what [`Cells::aggregated`] chose. Outside `over`
    /// and in a cell without a number the image is clear. Making the image
    /// takes time in step with the frame's pixels, for a grid of any size.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::RefCell, rc::Rc};
    ///
    /// use gpui_vis::{Raster, Rect, chart, palette, raster::{Cells, ramp}};
    ///
    /// let side = 4096;
    /// let value = |cell: usize| ((cell % side) as f32 / 90.0).sin() * ((cell / side) as f32 / 70.0).cos();
    /// let cells = Cells::new(side, (0..side * side).map(value));
    /// let colors = ramp((-1.0, 1.0), palette::viridis);
    /// let kept: Rc<RefCell<Option<Raster>>> = Rc::default();
    /// let element = chart(move |frame| {
    ///     let whole = Rect::new(0.0, 0.0, frame.width(), frame.height());
    ///     let raster = kept
    ///         .borrow_mut()
    ///         .get_or_insert_with(|| frame.rasterized_cells(&cells, whole, &colors))
    ///         .clone();
    ///     frame.draw(&raster);
    /// });
    /// ```
    pub fn rasterized_cells(&mut self, cells: &Cells, over: Rect, ramp: &Ramp) -> Raster {
        let scale = f64::from(self.window.scale_factor());
        let (origin, size) = (self.area.origin(), self.area.size());
        let pixels = |length: f64| {
            if length.is_finite() {
                (length * scale).ceil() as usize
            } else {
                0
            }
        };
        let over = (over.abs() - origin.to_vec2()).scale_from_origin(scale);
        self.rasterized(cells.painted(pixels(size.width), pixels(size.height), over, ramp))
    }

    /// Strokes the outline of `shape`.
    ///
    /// Shapes with a non-finite coordinate are skipped. Horizontal and vertical
    /// lines land on whole device pixels, so axis lines and rules stay crisp.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Circle, Line, Stroke, chart};
    ///
    /// let element = chart(|frame| {
    ///     frame.stroke(Line::new((0.0, 20.0), (200.0, 20.0)), gpui::black());
    ///     frame.stroke(Circle::new((100.0, 60.0), 30.0), Stroke::new(gpui::blue()).width(2.0));
    /// });
    /// ```
    pub fn stroke(&mut self, shape: impl Shape, stroke: impl Into<Stroke>) {
        let stroke = stroke.into();
        if let Some(line) = shape.as_line()
            && (line.p0.x == line.p1.x || line.p0.y == line.p1.y)
        {
            let length = (line.p1 - line.p0).hypot();
            if line.is_finite() && length > 0.0 {
                let hairline = 1.0 / f64::from(self.window.scale_factor());
                let half = stroke.width.max(hairline) / 2.0;
                // A period below one device pixel would draw as a solid line, in far more quads.
                let (dash, period) = match stroke.dash {
                    Some((dash, gap)) if dash + gap >= hairline => (dash, dash + gap),
                    _ => (length, f64::INFINITY),
                };
                let mut start = 0.0;
                while start < length {
                    let end = (start + dash).min(length);
                    let rule =
                        Rect::from_points(line.eval(start / length), line.eval(end / length));
                    let rule = if line.p0.x == line.p1.x {
                        rule.inflate(half, 0.0)
                    } else {
                        rule.inflate(0.0, half)
                    };
                    self.quad(
                        rule,
                        RoundedRectRadii::from_single_radius(0.0),
                        stroke.paint,
                    );
                    start += period;
                }
            }
            return;
        }
        let path = shape.into_path(CURVE_TOLERANCE);
        if path.is_finite() && !path.is_empty() {
            self.record(Item::Stroke {
                path,
                offset: self.offset,
                stroke,
            });
        }
    }

    /// Draws `item`, such as an axis or a label.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Label, chart};
    ///
    /// let element = chart(|frame| {
    ///     let center = frame.center();
    ///     frame.draw(Label::new("No data").at(center).centered());
    /// });
    /// ```
    pub fn draw(&mut self, item: impl Draw) {
        item.draw(self);
    }

    /// Returns the pointer's position in this frame while the pointer is over it.
    ///
    /// A chart that reads the pointer redraws as the pointer moves.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Circle, chart};
    ///
    /// let element = chart(|frame| {
    ///     if let Some(pointer) = frame.pointer() {
    ///         frame.fill(Circle::new(pointer, 4.0), gpui::red());
    ///     }
    /// });
    /// ```
    pub fn pointer(&self) -> Option<Point> {
        self.recording.reads_pointer.set(true);
        let pointer = self.recording.pointer? - self.offset;
        self.area.contains(pointer).then_some(pointer)
    }

    /// Calls `listener` with the position of each click inside this frame.
    ///
    /// The position is in this frame's coordinates. A listener from
    /// `cx.listener` fits, so a click can update the view.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::chart;
    ///
    /// let element = chart(|frame| {
    ///     frame.on_click(|point, _window, _cx| println!("clicked at {}, {}", point.x, point.y));
    /// });
    /// ```
    pub fn on_click(&mut self, listener: impl Fn(&Point, &mut Window, &mut App) + 'static) {
        let listener = self.listener(listener);
        self.recording.listeners.clicks.push(listener);
    }

    /// Calls `listener` as the pointer moves with the left button held, for a press inside this frame.
    ///
    /// The last call has `ended` set. A click is a drag that ends where it
    /// started. The listener that was registered when the button went down
    /// takes the whole drag, so what it captured stays as it was at the press.
    /// A new position is then the pressed one plus the pointer's travel.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::{cell::Cell, rc::Rc};
    ///
    /// use gpui_vis::{Circle, Point, chart};
    ///
    /// let center = Rc::new(Cell::new(Point::new(50.0, 50.0)));
    /// let element = chart(move |frame| {
    ///     let pressed = center.get();
    ///     frame.fill(Circle::new(pressed, 10.0), gpui::blue());
    ///     let center = center.clone();
    ///     frame.on_drag(move |drag, window, _| {
    ///         center.set(pressed + (drag.current - drag.start));
    ///         window.refresh();
    ///     });
    /// });
    /// ```
    pub fn on_drag(&mut self, listener: impl Fn(&Drag, &mut Window, &mut App) + 'static) {
        let listener = self.listener(listener);
        self.recording.listeners.drags.push(listener);
    }

    /// Shows the pointer as `style` while it is over `area`. A later area lies over an earlier one.
    pub(crate) fn cursor(&mut self, area: Rect, style: CursorStyle) {
        let area = area.abs() + self.offset;
        if area.is_finite() {
            self.recording.cursors.push((area, style));
        }
    }

    /// Calls `listener` for each wheel or pinch step over this frame.
    pub(crate) fn on_wheel(&mut self, listener: impl Fn(&Wheel, &mut Window, &mut App) + 'static) {
        let listener = self.listener(listener);
        self.recording.listeners.wheels.push(listener);
    }

    fn listener<E>(&self, handler: impl Fn(&E, &mut Window, &mut App) + 'static) -> Listener<E> {
        Listener {
            area: self.area + self.offset,
            offset: self.offset,
            handler: Rc::new(handler),
        }
    }

    /// Shows `content` in a box that floats beside `at`, above everything else in the window.
    ///
    /// The box sits above and to the right of the point. It moves to another
    /// side where the window's edge is in the way. Text takes the theme's
    /// color and size. Any element works as content, and a `String` is one.
    /// Nothing is shown for a point with a non-finite coordinate.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{chart, nearest, scale};
    ///
    /// let closes = [93.2, 95.4, 98.8, 99.9, 99.5];
    /// let element = chart(move |frame| {
    ///     let x = scale::Linear::new([0.0, 4.0], frame.x_range());
    ///     let y = scale::Linear::new(closes, frame.y_range());
    ///     let days: Vec<usize> = (0..closes.len()).collect();
    ///     let hovered = frame
    ///         .pointer()
    ///         .and_then(|pointer| nearest(&days, |day| x.at(*day as f64), pointer.x));
    ///     if let Some(day) = hovered {
    ///         let at = (x.at(day as f64), y.at(closes[day]));
    ///         frame.tooltip(at, format!("{:.2}", closes[day]));
    ///     }
    /// });
    /// ```
    pub fn tooltip(&mut self, at: impl Into<Point>, content: impl IntoElement) {
        let at = at.into() + self.offset;
        if at.is_finite() {
            self.recording.tooltips.push(Tooltip {
                at,
                content: content.into_any_element(),
            });
        }
    }

    /// Returns the value that `make` returned for `key` at this call site, and calls `make` only when `key` has changed.
    ///
    /// The chart keeps one value per call site between frames. A redraw that
    /// only moves a crosshair then reuses the layout or the path of the frame
    /// before. Put everything the value depends on into `key`, such as the
    /// frame's size and the visible domain. `make` gets this frame, so the
    /// value can be a [`Raster`] or depend on [`Frame::text_width`]. For a
    /// value that is costly to clone, return an `Rc`.
    ///
    /// Calls in a loop share one call site and therefore one value, so only
    /// the last key is kept.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Curve, chart, shape};
    ///
    /// let walk: Vec<f64> = (0..100_000).map(|step| f64::from(step % 97)).collect();
    /// let element = chart(move |frame| {
    ///     let (width, height) = (frame.width(), frame.height());
    ///     let line = frame.kept((width, height), |_| {
    ///         let steps = walk.iter().enumerate();
    ///         let points = steps.map(|(step, value)| (step as f64 * width / 1e5, height - value));
    ///         shape::line(shape::thinned(points), Curve::Linear)
    ///     });
    ///     frame.stroke(line, gpui::blue());
    /// });
    /// ```
    #[track_caller]
    pub fn kept<K, V>(&mut self, key: K, make: impl FnOnce(&mut Self) -> V) -> V
    where
        K: PartialEq + 'static,
        V: Clone + 'static,
    {
        let site = Location::caller();
        let kept = self.recording.kept.borrow();
        let value = kept
            .get(site)
            .and_then(|kept| kept.downcast_ref::<(K, V)>());
        if let Some((made_for, value)) = value
            && *made_for == key
        {
            return value.clone();
        }
        drop(kept);
        let value = make(self);
        let kept = Box::new((key, value.clone()));
        self.recording.kept.borrow_mut().insert(site, kept);
        value
    }

    /// Returns the width of `text` at `font_size`, in the chart's font.
    ///
    /// A layout that packs text, such as [`cloud::Cloud`](crate::cloud::Cloud),
    /// needs the width of each word before it draws one.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use gpui_vis::{Label, Rect, chart};
    ///
    /// let element = chart(|frame| {
    ///     let width = frame.text_width("Total", 14.0);
    ///     let center = frame.center();
    ///     frame.fill(Rect::from_center_size(center, (width + 12.0, 24.0)), gpui::yellow());
    ///     frame.draw(Label::new("Total").size(14.0).at(center).centered());
    /// });
    /// ```
    pub fn text_width(&mut self, text: impl Into<SharedString>, font_size: f64) -> f64 {
        f64::from(self.shape(text.into(), font_size, Hsla::default()).width())
    }

    /// Draws `text`, turned clockwise by `degrees` about `at`.
    ///
    /// Before the turn, `offset(width, ascent, cap height)` leads from `at` to the
    /// top left of the text's ascent box.
    pub(crate) fn text(
        &mut self,
        text: SharedString,
        font_size: f64,
        color: Hsla,
        at: Point,
        degrees: f64,
        offset: impl FnOnce(f64, f64, f64) -> Vec2,
    ) {
        let line = self.shape(text, font_size, color);
        let font = self.window.text_style().font();
        let text_system = self.window.text_system();
        let cap_height =
            f64::from(text_system.cap_height(text_system.resolve_font(&font), line.font_size));
        let (ascent, descent) = (f64::from(line.ascent), f64::from(line.descent).abs());
        if degrees % 360.0 == 0.0 {
            let origin = at + offset(f64::from(line.width()), ascent, cap_height);
            if origin.is_finite() {
                self.record(Item::Text {
                    line: Box::new(line),
                    origin: origin + self.offset,
                });
            }
            return;
        }
        if !self.svg_fonts_loaded() {
            return;
        }

        let family = format!("{}, sans-serif", font.family);
        let weight = font.weight.0.to_string();
        let style = match font.style {
            FontStyle::Normal => "normal",
            FontStyle::Italic => "italic",
            FontStyle::Oblique => "oblique",
        };
        let svg_font = SvgTextFont {
            family: &family,
            size: font_size as f32,
            weight: &weight,
            style,
        };
        let renderer = self.cx.svg_renderer();
        let Ok(width) = renderer.measure_text_width(&line.text, &svg_font) else {
            return;
        };
        let width = f64::from(width);
        let origin = offset(width, ascent, cap_height).to_point();
        let upright = Rect::from_origin_size(origin, (width, ascent + descent));
        // The SVG is laid out around `at`, so a label that moves keeps its cached image.
        let extent = Affine::rotate(degrees.to_radians())
            .transform_rect_bbox(upright)
            .inflate(1.0, 1.0)
            .expand();
        let area = extent + at.to_vec2() + self.offset;
        if !area.is_finite() {
            return;
        }
        let svg = format!(
            concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}">"#,
                r#"<text transform="translate({} {}) rotate({})" x="{}" y="{}" xml:space="preserve" "#,
                r#"font-family="{}" font-size="{}" font-weight="{}" font-style="{}">{}</text></svg>"#
            ),
            extent.width(),
            extent.height(),
            -extent.x0,
            -extent.y0,
            degrees,
            origin.x,
            origin.y + ascent,
            xml_escaped(&family),
            font_size,
            weight,
            style,
            xml_escaped(&line.text),
        );
        self.record(Item::TurnedText {
            svg: svg.into(),
            area,
            color,
        });
    }

    /// Reports whether the SVG renderer can draw text without stalling. The first call starts the load.
    fn svg_fonts_loaded(&mut self) -> bool {
        if let Some(fonts) = self.cx.try_global::<SvgFonts>() {
            return fonts.loaded;
        }
        self.cx.set_global(SvgFonts { loaded: false });
        let renderer = self.cx.svg_renderer();
        let load = self.cx.background_spawn(async move {
            let any = SvgTextFont {
                family: "sans-serif",
                size: 12.0,
                weight: "400",
                style: "normal",
            };
            renderer.measure_text_width("x", &any).ok();
        });
        self.cx
            .spawn(async move |cx| {
                load.await;
                cx.update(|cx| {
                    cx.set_global(SvgFonts { loaded: true });
                    cx.refresh_windows();
                });
            })
            .detach();
        false
    }

    fn shape(&mut self, text: SharedString, font_size: f64, color: Hsla) -> ShapedLine {
        let text = if text.contains('\n') {
            SharedString::from(text.replace('\n', " "))
        } else {
            text
        };
        let run = TextRun {
            len: text.len(),
            font: self.window.text_style().font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        self.window
            .text_system()
            .shape_line(text, px(font_size as f32), &[run], None)
    }

    /// Records `raster` stretched over `area`.
    pub(crate) fn image(&mut self, raster: Raster, area: Rect) {
        let area = area.abs() + self.offset;
        if area.is_finite() && area.area() > 0.0 {
            self.record(Item::Image { raster, area });
        }
    }

    fn quad(&mut self, rect: Rect, radii: RoundedRectRadii, background: Background) {
        if rect.is_finite() {
            self.record(Item::Quad {
                rect: rect.abs() + self.offset,
                radii,
                background,
            });
        }
    }

    fn record(&mut self, item: Item) {
        if self.recording.clip != self.clip {
            self.recording.clip = self.clip;
            self.recording.items.push(Item::Clip(self.clip));
        }
        self.recording.items.push(item);
    }
}

/// What a chart's closure drew, in the chart's coordinates.
pub(crate) struct Recording {
    theme: Theme,
    pointer: Option<Point>,
    reads_pointer: Cell<bool>,
    items: Vec<Item>,
    /// The clip of the last item recorded.
    clip: Option<Rect>,
    listeners: Listeners,
    /// Areas with their own pointer shape, in the chart's coordinates.
    cursors: Vec<(Rect, CursorStyle)>,
    tooltips: Vec<Tooltip>,
    kept: KeptValues,
}

/// Content to float beside a point. It is an element, which lives for one frame, so it stays out of `items`.
pub(crate) struct Tooltip {
    /// In the chart's coordinates.
    pub(crate) at: Point,
    pub(crate) content: AnyElement,
}

enum Item {
    Quad {
        rect: Rect,
        radii: RoundedRectRadii,
        background: Background,
    },
    Fill {
        path: BezPath,
        offset: Vec2,
        background: Background,
    },
    Stroke {
        path: BezPath,
        offset: Vec2,
        stroke: Stroke,
    },
    /// Boxed because a shaped line is about 3 kB, twenty times the other variants.
    Text {
        line: Box<ShapedLine>,
        origin: Point,
    },
    /// Text at an angle, as an SVG document. GPUI draws glyphs upright only.
    TurnedText {
        svg: SharedString,
        area: Rect,
        color: Hsla,
    },
    Image {
        raster: Raster,
        area: Rect,
    },
    /// Cuts the items after it to a rectangle, or lifts the cut.
    Clip(Option<Rect>),
}

/// The kinds of item that GPUI draws as one kind of primitive each.
#[derive(Clone, Copy, PartialEq)]
enum Batch {
    Quads,
    Paths,
}

impl Item {
    /// Returns the batch this item can share with its neighbors, if any.
    ///
    /// Primitives of one kind keep their order inside a GPUI layer. Text is
    /// left out, because a line mixes glyphs, emoji and underlines.
    fn batch(&self) -> Option<Batch> {
        match self {
            Item::Quad { .. } => Some(Batch::Quads),
            Item::Fill { .. } | Item::Stroke { .. } => Some(Batch::Paths),
            Item::Text { .. } | Item::TurnedText { .. } | Item::Image { .. } | Item::Clip(_) => {
                None
            }
        }
    }
}

impl Recording {
    pub(crate) fn new(theme: Theme, pointer: Option<Point>, kept: KeptValues) -> Self {
        Self {
            kept,
            theme,
            pointer,
            reads_pointer: Cell::new(false),
            items: Vec::new(),
            clip: None,
            listeners: Listeners::default(),
            cursors: Vec::new(),
            tooltips: Vec::new(),
        }
    }

    pub(crate) fn theme(&self) -> &Theme {
        &self.theme
    }

    pub(crate) fn tooltips(&mut self) -> Vec<Tooltip> {
        std::mem::take(&mut self.tooltips)
    }

    pub(crate) fn reads_pointer(&self) -> bool {
        self.reads_pointer.get()
    }

    pub(crate) fn cursors(&mut self) -> Vec<(Rect, CursorStyle)> {
        std::mem::take(&mut self.cursors)
    }

    pub(crate) fn listeners(&mut self) -> Listeners {
        std::mem::take(&mut self.listeners)
    }

    /// Paints the recording with the chart's top left at `origin`, and leaves it empty.
    ///
    /// `outlines` holds the last frame's outlines on the way in and this frame's on the way out.
    pub(crate) fn replay(
        &mut self,
        origin: gpui::Point<Pixels>,
        outlines: &mut Outlines,
        window: &mut Window,
        cx: &mut App,
    ) {
        let at = |local: Point| point(origin.x + px(local.x as f32), origin.y + px(local.y as f32));
        let placed = |offset: Vec2| Vec2::new(origin.x.into(), origin.y.into()) + offset;
        let bounds = |rect: &Rect| {
            Bounds::new(
                at(rect.origin()),
                size(px(rect.width() as f32), px(rect.height() as f32)),
            )
        };
        let mut paint = |item: Item, mask: Option<ContentMask<Pixels>>, window: &mut Window| {
            window.with_content_mask(mask, |window| match item {
                Item::Quad {
                    rect,
                    radii,
                    background,
                } => {
                    let corners = Corners {
                        top_left: px(radii.top_left as f32),
                        top_right: px(radii.top_right as f32),
                        bottom_right: px(radii.bottom_right as f32),
                        bottom_left: px(radii.bottom_left as f32),
                    };
                    window.paint_quad(gpui::fill(bounds(&rect), background).corner_radii(corners));
                }
                Item::Fill {
                    path,
                    offset,
                    background,
                } => {
                    let outline = outlines.built(path, Outline::Fill, placed(offset), |path| {
                        let builder =
                            PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
                                fill_rule: FillRule::NonZero,
                            }));
                        built(builder, path, at(offset.to_point()))
                    });
                    if let Some(outline) = outline {
                        window.paint_path(outline, background);
                    }
                }
                Item::Stroke {
                    path,
                    offset,
                    stroke,
                } => {
                    let (width, dash) = (stroke.width, stroke.dash);
                    let style = Outline::Stroke { width, dash };
                    let outline = outlines.built(path, style, placed(offset), |path| {
                        let mut builder = PathBuilder::stroke(px(width as f32));
                        if let Some((dash, gap)) = dash {
                            builder = builder.dash_array(&[px(dash as f32), px(gap as f32)]);
                        }
                        built(builder, path, at(offset.to_point()))
                    });
                    if let Some(outline) = outline {
                        window.paint_path(outline, stroke.paint);
                    }
                }
                Item::Text { line, origin } => {
                    let height = line.ascent + line.descent;
                    line.paint(at(origin), height, TextAlign::Left, None, window, cx)
                        .ok();
                }
                Item::TurnedText { svg, area, color } => {
                    // The whole document is the cache key, so two labels never share an image.
                    let (key, data) = (svg.clone(), Some(svg.as_bytes()));
                    window
                        .paint_svg(
                            bounds(&area),
                            key,
                            data,
                            TransformationMatrix::unit(),
                            color,
                            cx,
                        )
                        .ok();
                }
                Item::Image { raster, area } => {
                    let (area, round) = (bounds(&area), Corners::default());
                    window
                        .paint_image(area, area, round, raster.image(), 0, false)
                        .ok();
                }
                Item::Clip(_) => {}
            });
        };
        let mut mask = None;
        let mut items = std::mem::take(&mut self.items).into_iter().peekable();
        while let Some(item) = items.next() {
            let batch = item.batch();
            if let Item::Clip(clip) = &item {
                mask = clip.as_ref().map(|clip| ContentMask {
                    bounds: bounds(clip),
                });
            } else if batch.is_none() {
                paint(item, mask, window);
            } else {
                // GPUI orders each primitive against all others. A layer is ordered once.
                window.paint_layer(|window| {
                    paint(item, mask, window);
                    while let Some(item) = items.next_if(|next| next.batch() == batch) {
                        paint(item, mask, window);
                    }
                });
            }
        }
        outlines.finish_frame();
    }
}

/// Feeds `path` to `builder` and places its origin at `origin`. GPUI takes a curve's end point first.
fn built(
    mut builder: PathBuilder,
    path: &BezPath,
    origin: gpui::Point<Pixels>,
) -> Option<gpui::Path> {
    let at = |local: Point| point(px(local.x as f32), px(local.y as f32));
    for element in path.elements() {
        match *element {
            PathEl::MoveTo(to) => builder.move_to(at(to)),
            PathEl::LineTo(to) => builder.line_to(at(to)),
            PathEl::QuadTo(control, to) => builder.curve_to(at(to), at(control)),
            PathEl::CurveTo(first, second, to) => {
                builder.cubic_bezier_to(at(to), at(first), at(second));
            }
            PathEl::ClosePath => builder.close(),
        }
    }
    builder.translate(origin);
    builder.build().ok()
}

fn xml_escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Records what `draw` puts into a frame 200 wide and 100 high, with the pointer at (30, 40).
#[cfg(test)]
pub(crate) fn record(
    cx: &mut gpui::TestAppContext,
    draw: impl FnOnce(&mut Frame<'_>),
) -> Recording {
    cx.add_empty_window().update(|window, cx| {
        let pointer = Some(Point::new(30.0, 40.0));
        let mut recording = Recording::new(Theme::light(), pointer, KeptValues::default());
        draw(&mut Frame::new(
            window,
            cx,
            &mut recording,
            Size::new(200.0, 100.0),
        ));
        recording
    })
}

/// Loads the SVG renderer's fonts, so that turned text is recorded from here on.
#[cfg(test)]
pub(crate) fn load_svg_fonts(cx: &mut gpui::TestAppContext) {
    record(cx, |frame| {
        frame.svg_fonts_loaded();
    });
    cx.run_until_parked();
}

#[cfg(test)]
impl Recording {
    /// Returns the area of each recorded turned label, in chart coordinates.
    pub(crate) fn turned_texts(&self) -> Vec<Rect> {
        let area = |item: &Item| match item {
            Item::TurnedText { area, .. } => Some(*area),
            _ => None,
        };
        self.items.iter().filter_map(area).collect()
    }

    /// Returns the bounding box of each recorded fill and stroke that is not a quad, in chart coordinates.
    pub(crate) fn paths(&self) -> Vec<Rect> {
        let path = |item: &Item| match item {
            Item::Fill { path, offset, .. } | Item::Stroke { path, offset, .. } => {
                Some(path.bounding_box() + *offset)
            }
            _ => None,
        };
        self.items.iter().filter_map(path).collect()
    }

    /// Returns how many elements each recorded path has.
    pub(crate) fn path_lengths(&self) -> Vec<usize> {
        let length = |item: &Item| match item {
            Item::Fill { path, .. } | Item::Stroke { path, .. } => Some(path.elements().len()),
            _ => None,
        };
        self.items.iter().filter_map(length).collect()
    }

    /// Returns each recorded image with its area, in chart coordinates.
    pub(crate) fn images(&self) -> Vec<(Raster, Rect)> {
        let image = |item: &Item| match item {
            Item::Image { raster, area } => Some((raster.clone(), *area)),
            _ => None,
        };
        self.items.iter().filter_map(image).collect()
    }

    /// Returns the recorded quads, in chart coordinates. Rules and dashes are quads.
    pub(crate) fn quads(&self) -> Vec<Rect> {
        let quad = |item: &Item| match item {
            Item::Quad { rect, .. } => Some(*rect),
            _ => None,
        };
        self.items.iter().filter_map(quad).collect()
    }

    /// Returns the recorded labels with the horizontal middle of each, in chart coordinates.
    pub(crate) fn texts(&self) -> Vec<(String, f64)> {
        let text = |item: &Item| match item {
            Item::Text { line, origin } => Some((
                line.text.to_string(),
                origin.x + f64::from(line.width()) / 2.0,
            )),
            _ => None,
        };
        self.items.iter().filter_map(text).collect()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, red};
    use kurbo::{Circle, Line};

    use super::*;

    #[gpui::test]
    fn rectangles_and_rules_become_quads(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.fill(Rect::new(10.0, 20.0, 30.0, 60.0), red());
            frame.stroke(Line::new((0.0, 10.0), (200.0, 10.0)), red());
            frame.stroke(
                Line::new((10.0, 0.0), (10.0, 100.0)),
                Stroke::new(red()).width(3.0),
            );
        });
        let rects: Vec<Rect> = recording
            .items
            .iter()
            .map(|item| match item {
                Item::Quad { rect, .. } => *rect,
                _ => panic!("expected a quad"),
            })
            .collect();
        assert_eq!(
            rects,
            [
                Rect::new(10.0, 20.0, 30.0, 60.0),
                Rect::new(0.0, 9.5, 200.0, 10.5),
                Rect::new(8.5, 0.0, 11.5, 100.0),
            ]
        );
    }

    #[gpui::test]
    fn a_dashed_rule_becomes_one_quad_per_dash(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let dashed = Stroke::new(red()).dashed(4.0, 2.0);
            frame.stroke(Line::new((0.0, 10.0), (15.0, 10.0)), dashed);
            frame.stroke(Line::new((20.0, 30.0), (20.0, 21.0)), dashed);
        });
        let rects: Vec<Rect> = recording
            .items
            .iter()
            .map(|item| match item {
                Item::Quad { rect, .. } => *rect,
                _ => panic!("expected a quad"),
            })
            .collect();
        assert_eq!(
            rects,
            [
                Rect::new(0.0, 9.5, 4.0, 10.5),
                Rect::new(6.0, 9.5, 10.0, 10.5),
                Rect::new(12.0, 9.5, 15.0, 10.5),
                Rect::new(19.5, 26.0, 20.5, 30.0),
                Rect::new(19.5, 21.0, 20.5, 24.0),
            ]
        );
    }

    #[gpui::test]
    fn a_dashed_slanted_line_stays_one_path(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let dashed = Stroke::new(red()).dashed(4.0, 2.0);
            frame.stroke(Line::new((0.0, 0.0), (10.0, 10.0)), dashed);
        });
        assert!(matches!(
            recording.items[..],
            [Item::Stroke { stroke, .. }] if stroke.dash == Some((4.0, 2.0))
        ));
    }

    #[gpui::test]
    fn a_flipped_rectangle_is_normalized(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.fill(Rect::new(30.0, 60.0, 10.0, 20.0), red())
        });
        assert!(matches!(
            recording.items[..],
            [Item::Quad { rect, .. }] if rect == Rect::new(10.0, 20.0, 30.0, 60.0)
        ));
    }

    #[gpui::test]
    fn rasterized_dots_are_an_image_of_the_frame_in_device_pixels(cx: &mut TestAppContext) {
        let margin = Margin {
            top: 10.0,
            right: 20.0,
            bottom: 30.0,
            left: 40.0,
        };
        let mut scale = 0.0;
        let recording = record(cx, |frame| {
            scale = frame.window.scale_factor();
            let mut plot = frame.inset(margin);
            let dots = [(70.0, 30.0), (f64::NAN, 5.0), (500.0, 30.0)];
            let raster = plot.rasterized_dots(dots, 2.0, red());
            plot.draw(&raster);
            plot.draw(&raster);
        });
        let [(raster, area), (again, _)] = &recording.images()[..] else {
            panic!("expected the image twice");
        };
        assert_eq!(*area, Rect::new(40.0, 10.0, 180.0, 70.0));
        assert_eq!(raster.image(), again.image());
        let image = raster.image();
        let (columns, rows) = ((140.0 * scale) as usize, (60.0 * scale) as usize);
        let size = image.size(0);
        assert_eq!(
            (size.width.0 as usize, size.height.0 as usize),
            (columns, rows)
        );
        let opacity = |x: f32, y: f32| {
            let cell = (y * scale) as usize * columns + (x * scale) as usize;
            image.as_bytes(0).expect("one frame")[4 * cell + 3]
        };
        assert_eq!(opacity(70.0, 30.0), 255);
        assert_eq!(opacity(70.0, 35.0), 0);
        assert_eq!(opacity(139.0, 30.0), 0);
    }

    #[gpui::test]
    fn rasterized_cells_fill_the_rectangle_they_are_stretched_over(cx: &mut TestAppContext) {
        let mut scale = 0.0;
        let recording = record(cx, |frame| {
            scale = frame.window.scale_factor();
            let cells = Cells::new(2, [0.0, 1.0, 1.0, 0.0]);
            let colors = Ramp::new((0.0, 1.0), [red(), gpui::blue()].map(bgra));
            let over = Rect::new(100.0, 0.0, 200.0, 100.0);
            let raster = frame.rasterized_cells(&cells, over, &colors);
            frame.draw(&raster);
            frame.draw(raster.stretched_over(Rect::new(-50.0, 20.0, 350.0, 220.0)));
        });
        let [(raster, area), (_, stretched)] = &recording.images()[..] else {
            panic!("expected the image twice");
        };
        assert_eq!(*area, Rect::new(0.0, 0.0, 200.0, 100.0));
        assert_eq!(*stretched, Rect::new(-50.0, 20.0, 350.0, 220.0));
        let image = raster.image();
        let columns = (200.0 * scale) as usize;
        let pixel = |x: f32, y: f32| {
            let cell = (y * scale) as usize * columns + (x * scale) as usize;
            let bytes = image.as_bytes(0).expect("one frame");
            [0, 1, 2, 3].map(|channel| bytes[4 * cell + channel])
        };
        assert_eq!(pixel(50.0, 50.0), [0; 4]);
        assert_eq!(pixel(125.0, 25.0), [0, 0, 255, 255]);
        assert_eq!(pixel(175.0, 25.0), [255, 0, 0, 255]);
        assert_eq!(pixel(125.0, 75.0), [255, 0, 0, 255]);
    }

    #[gpui::test]
    fn rasterized_colored_dots_keep_each_color_and_the_order(cx: &mut TestAppContext) {
        let mut scale = 0.0;
        let recording = record(cx, |frame| {
            scale = frame.window.scale_factor();
            let dots = [
                ((50.0, 50.0), red()),
                ((150.0, 50.0), red()),
                ((150.0, 50.0), gpui::blue()),
            ];
            let raster = frame.rasterized_colored_dots(dots, 4.0);
            frame.draw(&raster);
        });
        let [(raster, area)] = &recording.images()[..] else {
            panic!("expected one image");
        };
        assert_eq!(*area, Rect::new(0.0, 0.0, 200.0, 100.0));
        let image = raster.image();
        let columns = (200.0 * scale) as usize;
        let pixel = |x: f32, y: f32| {
            let cell = (y * scale) as usize * columns + (x * scale) as usize;
            let bytes = image.as_bytes(0).expect("one frame");
            [0, 1, 2, 3].map(|channel| bytes[4 * cell + channel])
        };
        assert_eq!(pixel(50.0, 50.0), [0, 0, 255, 255]);
        assert_eq!(pixel(150.0, 50.0), [255, 0, 0, 255]);
        assert_eq!(pixel(100.0, 50.0), [0; 4]);
    }

    #[gpui::test]
    fn a_frame_without_area_gives_an_image_that_is_not_drawn(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let mut none = frame.inset(Margin {
                left: 300.0,
                ..Margin::default()
            });
            let raster = none.rasterized_dots([(1.0, 1.0)], 2.0, red());
            none.draw(&raster);
        });
        assert!(recording.images().is_empty());
    }

    #[gpui::test]
    fn a_filled_circle_becomes_a_quad_with_round_corners(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.fill(Circle::new((50.0, 40.0), 4.0), red());
        });
        let [Item::Quad { rect, radii, .. }] = recording.items[..] else {
            panic!("expected one quad");
        };
        assert_eq!(rect, Rect::new(46.0, 36.0, 54.0, 44.0));
        assert_eq!(radii, RoundedRectRadii::from_single_radius(4.0));
    }

    #[gpui::test]
    fn slanted_lines_outlines_and_paths_stay_paths(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.stroke(Line::new((0.0, 0.0), (10.0, 10.0)), red());
            frame.stroke(Circle::new((50.0, 50.0), 4.0), red());
            let mut triangle = BezPath::new();
            triangle.move_to((0.0, 0.0));
            triangle.line_to((10.0, 0.0));
            triangle.line_to((5.0, 8.0));
            triangle.close_path();
            frame.fill(&triangle, red());
        });
        assert!(matches!(
            recording.items[..],
            [Item::Stroke { .. }, Item::Stroke { .. }, Item::Fill { .. }]
        ));
    }

    #[gpui::test]
    fn non_finite_shapes_are_skipped(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.fill(Rect::new(0.0, f64::NAN, 10.0, 10.0), red());
            frame.fill(Circle::new((f64::INFINITY, 0.0), 2.0), red());
            frame.stroke(Line::new((0.0, 0.0), (f64::NAN, 5.0)), red());
            frame.stroke(Line::new((10.0, f64::NAN), (10.0, 5.0)), red());
            let mut broken = BezPath::new();
            broken.move_to((0.0, 0.0));
            broken.line_to((f64::NAN, 1.0));
            frame.stroke(&broken, red());
            frame.fill(BezPath::new(), red());
            frame.draw(crate::Label::new("lost").at((f64::NAN, 0.0)));
        });
        assert!(recording.items.is_empty());
    }

    #[gpui::test]
    fn an_inset_frame_has_its_own_origin_and_size(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let margin = Margin {
                top: 10.0,
                right: 20.0,
                bottom: 30.0,
                left: 40.0,
            };
            let mut plot = frame.inset(margin);
            assert_eq!((plot.width(), plot.height()), (140.0, 60.0));
            assert_eq!(plot.x_range(), (0.0, 140.0));
            assert_eq!(plot.y_range(), (60.0, 0.0));
            plot.fill(Rect::new(0.0, 0.0, 5.0, 5.0), red());
            let mut slant = BezPath::new();
            slant.move_to((0.0, 0.0));
            slant.line_to((5.0, 5.0));
            plot.stroke(slant, red());
        });
        assert!(matches!(
            recording.items[..],
            [Item::Quad { rect, .. }, Item::Stroke { offset, .. }]
                if rect == Rect::new(40.0, 10.0, 45.0, 15.0) && offset == Vec2::new(40.0, 10.0)
        ));
    }

    #[gpui::test]
    fn a_translated_frame_draws_around_its_new_origin(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let margin = Margin {
                top: 10.0,
                left: 40.0,
                ..Margin::default()
            };
            let mut plot = frame.inset(margin);
            let mut centered = plot.translated(plot.center());
            assert_eq!((centered.width(), centered.height()), (160.0, 90.0));
            assert_eq!(centered.center(), Point::ORIGIN);
            assert_eq!(centered.x_range(), (-80.0, 80.0));
            assert_eq!(centered.y_range(), (45.0, -45.0));
            centered.fill(Rect::new(0.0, 0.0, 5.0, 5.0), red());
            let mut slant = BezPath::new();
            slant.move_to((0.0, 0.0));
            slant.line_to((5.0, 5.0));
            centered.stroke(slant, red());
            centered
                .clipped()
                .fill(Rect::new(0.0, 0.0, 1.0, 1.0), red());

            let mut corner = centered.inset(Margin::default());
            assert_eq!(corner.x_range(), (0.0, 160.0));
            corner.fill(Rect::new(0.0, 0.0, 1.0, 1.0), red());
        });
        assert!(matches!(
            recording.items[..],
            [
                Item::Quad { rect, .. },
                Item::Stroke { offset, .. },
                Item::Clip(Some(clip)),
                Item::Quad { .. },
                Item::Clip(None),
                Item::Quad { rect: corner, .. },
            ] if rect == Rect::new(120.0, 55.0, 125.0, 60.0)
                && offset == Vec2::new(120.0, 55.0)
                && clip == Rect::new(40.0, 10.0, 200.0, 100.0)
                && corner == Rect::new(40.0, 10.0, 41.0, 11.0)
        ));
    }

    #[gpui::test]
    fn a_translated_frame_reports_the_pointer_from_its_new_origin(cx: &mut TestAppContext) {
        record(cx, |frame| {
            let centered = frame.translated(frame.center());
            assert_eq!(centered.pointer(), Some(Point::new(-70.0, -10.0)));
            let past = Margin {
                left: 50.0,
                ..Margin::default()
            };
            let mut plot = frame.inset(past);
            assert_eq!(plot.translated((10.0, 10.0)).pointer(), None);
        });
    }

    #[gpui::test]
    fn a_clipped_frame_marks_where_its_clip_starts_and_ends(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let margin = Margin {
                top: 10.0,
                right: 20.0,
                bottom: 30.0,
                left: 40.0,
            };
            let mut plot = frame.inset(margin);
            plot.fill(Rect::new(0.0, 0.0, 5.0, 5.0), red());
            plot.clipped().fill(Rect::new(-5.0, -5.0, 5.0, 5.0), red());
            let mut clipped = plot.clipped();
            assert_eq!((clipped.width(), clipped.height()), (140.0, 60.0));
            clipped.fill(Rect::new(0.0, 0.0, 1.0, 1.0), red());
            plot.fill(Rect::new(0.0, 0.0, 2.0, 2.0), red());
        });
        assert!(matches!(
            recording.items[..],
            [
                Item::Quad { .. },
                Item::Clip(Some(clip)),
                Item::Quad { rect, .. },
                Item::Quad { .. },
                Item::Clip(None),
                Item::Quad { .. },
            ] if clip == Rect::new(40.0, 10.0, 180.0, 70.0) && rect == Rect::new(35.0, 5.0, 45.0, 15.0)
        ));
    }

    #[gpui::test]
    fn nested_clips_intersect_and_pass_to_inset_frames(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let left = Margin {
                left: 50.0,
                ..Margin::default()
            };
            let top = Margin {
                top: 20.0,
                ..Margin::default()
            };
            let mut outer = frame.inset(left);
            let mut clipped = outer.clipped();
            let mut inner = clipped.inset(top);
            inner.fill(Rect::new(0.0, 0.0, 1.0, 1.0), red());
            inner.clipped().fill(Rect::new(0.0, 0.0, 1.0, 1.0), red());
        });
        assert!(matches!(
            recording.items[..],
            [Item::Clip(Some(outer)), Item::Quad { .. }, Item::Clip(Some(inner)), Item::Quad { .. }]
                if outer == Rect::new(50.0, 0.0, 200.0, 100.0)
                    && inner == Rect::new(50.0, 20.0, 200.0, 100.0)
        ));
    }

    #[gpui::test]
    fn the_pointer_is_reported_in_frame_coordinates_and_only_inside(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            assert_eq!(frame.pointer(), Some(Point::new(30.0, 40.0)));
            let near = Margin {
                top: 10.0,
                left: 10.0,
                ..Margin::default()
            };
            assert_eq!(frame.inset(near).pointer(), Some(Point::new(20.0, 30.0)));
            let past = Margin {
                left: 50.0,
                ..Margin::default()
            };
            assert_eq!(frame.inset(past).pointer(), None);
        });
        assert!(recording.reads_pointer());
    }

    #[gpui::test]
    fn a_turned_label_waits_for_the_svg_fonts(cx: &mut TestAppContext) {
        let turned = |frame: &mut Frame<'_>| {
            let label = crate::Label::new("A turned <label> & more").size(10.0);
            frame.draw(label.at((100.0, 50.0)).centered().rotated(-90.0));
        };
        assert!(record(cx, turned).items.is_empty());
        cx.run_until_parked();
        let recording = record(cx, turned);
        let [Item::TurnedText { svg, area, .. }] = &recording.items[..] else {
            panic!("expected one turned label");
        };
        assert!(area.height() > area.width());
        assert!(area.contains(Point::new(100.0, 50.0)));
        assert_eq!(area.expand(), *area);
        assert!(svg.contains("rotate(-90)"));
        assert!(svg.contains(">A turned &lt;label&gt; &amp; more</text>"));
    }

    #[gpui::test]
    fn a_turned_label_keeps_its_svg_when_it_moves(cx: &mut TestAppContext) {
        load_svg_fonts(cx);
        let recording = record(cx, |frame| {
            frame.draw(crate::Label::new("Close").at((20.0, 50.0)).rotated(-45.0));
            frame
                .inset(Margin {
                    left: 30.5,
                    ..Margin::default()
                })
                .draw(crate::Label::new("Close").at((20.0, 10.0)).rotated(-45.0));
        });
        let [
            Item::TurnedText {
                svg: first,
                area: first_area,
                ..
            },
            Item::TurnedText {
                svg: second,
                area: second_area,
                ..
            },
        ] = &recording.items[..]
        else {
            panic!("expected two turned labels");
        };
        assert_eq!(first, second);
        assert_eq!(*second_area, *first_area + Vec2::new(30.5, -40.0));
    }

    #[gpui::test]
    fn a_full_turn_stays_plain_text(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            frame.draw(crate::Label::new("abcd").at((100.0, 50.0)).rotated(0.0));
            frame.draw(crate::Label::new("abcd").at((100.0, 50.0)).rotated(360.0));
            frame.draw(crate::Label::new("abcd").at((100.0, 50.0)));
        });
        let texts = recording.texts();
        assert_eq!(texts.len(), 3);
        assert!(texts.iter().all(|text| *text == texts[0]));
    }

    #[gpui::test]
    fn labels_are_placed_from_their_measured_size(cx: &mut TestAppContext) {
        let recording = record(cx, |frame| {
            let width = frame.text_width("abcd", 10.0);
            assert!(width > 0.0);
            frame.draw(
                crate::Label::new("abcd")
                    .size(10.0)
                    .at((100.0, 50.0))
                    .left_of(),
            );
            frame.draw(
                crate::Label::new("abcd")
                    .size(10.0)
                    .at((100.0, 50.0))
                    .centered(),
            );
            frame.draw(crate::Label::new("abcd").size(10.0).at((100.0, 50.0)));
        });
        let lefts: Vec<f64> = recording
            .items
            .iter()
            .map(|item| match item {
                Item::Text { line, origin } => origin.x + f64::from(line.width()),
                _ => panic!("expected text"),
            })
            .collect();
        let width = lefts[2] - 100.0;
        assert_eq!(lefts, [100.0, 100.0 + width / 2.0, 100.0 + width]);
    }
}
