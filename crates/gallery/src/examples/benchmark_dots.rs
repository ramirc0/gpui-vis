//! A scatter plot of 1,000,000 dots or more, to show what a redraw costs. Scroll or pinch to zoom, drag to pan.
//!
//! The dots are one image. A pointer move draws the same image. A zoom or a pan asks for a new
//! image, which is made off the main thread, as are the points when the page opens. Until an
//! image is there, the page stretches the last one. See `zooming` for drafts and full images.
//! The hovered dot is looked up among the points near the pointer, whatever the image shows.
//!
//! A drag with shift held draws a lasso. At the release the points inside are found off the
//! main thread. The plot is dimmed and the selected dots are drawn over it, as a second image
//! that is made with each image of the dots. A click with shift held clears the selection.
//!
//! The heat scatter page colors each dot by how dense the points are around it. The ROOTS page
//! reads 5,785,741 points of a t-SNE from a file that `just roots-data` downloads, and colors
//! each by its language.

use std::{
    cell::RefCell,
    env, fs,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
    thread,
    time::Instant,
};

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Task, Window,
    div,
};
use gpui_vis::{
    Circle, Label, Legend, Margin, Point, PointGrid, Rect, Theme, axis, chart,
    format::Format,
    grid,
    lasso::{Lasso, LassoDrag},
    nearest_point, palette,
    raster::{Coverage, Levels, Painting, bgra},
    scale,
    stats::Density2d,
    zoom::PlaneZoom,
};

use crate::{
    data::{clustered_points, roessler_attractor},
    pace::logs,
    zooming::{Marks, OnZoom, Refining, Shown, View, on_zoom_by_axis},
};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 40.0,
    left: 48.0,
};

/// How far from the pointer a dot may lie and be the hovered one.
const HOVER_REACH: f64 = 40.0;

struct BenchmarkDotsExample {
    /// `None` until the points are made.
    data: Option<Data>,
    /// Why there are no points, once making them has failed.
    problem: Option<String>,
    /// Makes the points off the main thread.
    _making: Task<()>,
    /// Makes the levels of the points off the main thread, once the points are shown.
    leveling: Option<Task<()>>,
    zoom: PlaneZoom,
    refining: Refining<Built>,
    /// The images of the dots.
    shown: Rc<RefCell<Shown>>,
    /// The lasso being drawn, in the plot's coordinates.
    lasso: Option<Lasso>,
    selection: Option<Arc<Selection>>,
    /// Finds the points inside a lasso off the main thread.
    selecting: Option<Task<()>>,
    /// The images of the selected dots, which lie over the dimmed plot.
    picked: Rc<RefCell<Shown>>,
}

/// The points inside the last lasso.
struct Selection {
    count: usize,
    /// The selected points as dots of one color.
    look: Look,
}

impl Selection {
    /// Returns the points of `data` inside `lasso`, a polygon over the data. Returns `None` if it holds none.
    ///
    /// The points keep the order and the levels of the page's dots, so a
    /// selection of millions costs one test per point and no sort.
    fn inside(lasso: &Lasso, data: &Data) -> Option<Self> {
        let started = Instant::now();
        let inside = |point: Point| lasso.contains(point);
        let orange = Theme::default().palette[2];
        let look = match &data.look {
            Look::Plain { dots, .. } => Look::Plain {
                color: bgra(orange.opacity(0.6)),
                dots: Arc::new(dots.kept(inside, |weight| weight)),
                counts: Arc::default(),
            },
            Look::Colored(dots, merged) => {
                let color = bgra(orange);
                Look::Colored(Arc::new(dots.kept(inside, |_| color)), *merged)
            }
        };
        let count = match &look {
            Look::Plain { dots, .. } => dots.len(),
            Look::Colored(dots, _) => dots.len(),
        };
        if logs() {
            let took = started.elapsed().as_secs_f64() * 1000.0;
            eprintln!("selected {count} points in {took:.1} ms");
        }
        (count > 0).then_some(Self { count, look })
    }
}

/// What an image is made from. A clone shares the points.
#[derive(Clone)]
struct Data {
    points: Arc<[(f64, f64)]>,
    /// The points by place, so that hover takes only the ones near the pointer.
    grid: Arc<PointGrid>,
    /// The least and greatest x, then y, found once because the points are many.
    extent: ((f64, f64), (f64, f64)),
    look: Look,
    /// The name of each point's group, for pages whose points have one.
    groups: Option<Arc<Groups>>,
}

/// The groups of a page's points, such as languages, the largest first.
struct Groups {
    names: Vec<String>,
    /// The index of each point's group in `names`.
    of_point: Vec<u8>,
}

/// How the dots are filled, in the bytes of an image.
#[derive(Clone)]
enum Look {
    /// One color. Dots that overlap darken.
    Plain {
        color: [u8; 4],
        /// Each point counts once. A dot that stands for a crowd counts as often as the crowd is large.
        dots: Arc<Levels<f32>>,
        /// The counts of the last image, kept for their memory. Fresh memory for a
        /// window of counts costs more than painting the dots into it.
        counts: Arc<Mutex<Coverage>>,
    },
    /// A color per point. A dot covers the ones below it in the plot. With the
    /// points comes what gives the color of a dot that stands for a crowd.
    Colored(Arc<Levels<[u8; 4]>>, fn(&[[u8; 4]]) -> [u8; 4]),
}

impl Look {
    /// Returns the dots as discs of `radius` pixels in an image of `size` pixels that spans `over`.
    fn painted(&self, (columns, rows): (usize, usize), over: Rect, radius: f64) -> Painting {
        match self {
            Look::Plain {
                color,
                dots,
                counts,
            } => {
                // One build runs at a time, so the lock is free.
                let mut counts = counts
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                counts.reset(columns, rows);
                counts.add_levels(dots, over, radius);
                counts.painted(*color)
            }
            Look::Colored(dots, _) => {
                let mut painting = Painting::new(columns, rows);
                painting.add_levels(dots, over, radius);
                painting.finished()
            }
        }
    }
}

/// The pixels of one view. They are made on any thread.
struct Built {
    view: View,
    dots: Painting,
    /// The selected dots alone, with the selection they belong to.
    picked: Option<(Arc<Selection>, Painting)>,
}

/// A lasso over the data, and the drag that drew it in the plot's coordinates.
type Lassoed = (Lasso, LassoDrag);

/// Opens the page with two loose clusters.
pub fn open(cx: &mut App) -> AnyView {
    opened(|| Ok(Data::plain(&clustered_points(1_000_000), 0.15)), cx)
}

/// Opens the page with 5,000,000 points of the Rössler attractor, the example of jupyter-scatter.
pub fn open_roessler(cx: &mut App) -> AnyView {
    opened(|| Ok(Data::plain(&roessler_attractor(5_000_000), 0.02)), cx)
}

/// Opens the page with 20,000,000 points in two loose clusters.
///
/// So many are painted through levels of detail: where dots cover a spot
/// many times over, one dot stands for the crowd.
pub fn open_crowd(cx: &mut App) -> AnyView {
    opened(|| Ok(Data::plain(&clustered_points(20_000_000), 0.01)), cx)
}

/// Opens the page as a heat scatter: each dot takes the color of the density around it.
///
/// The density is that of R's `MASS::kde2d` on 256 by 256 nodes, blended
/// between the nodes, with a reversed Spectral ramp from the least to the
/// greatest density of a point.
pub fn open_heat(cx: &mut App) -> AnyView {
    opened(
        || {
            let points = clustered_points(1_000_000);
            let density = Density2d::new(points.iter().copied(), 256);
            let around = |point: &(f64, f64)| {
                let density = density.as_ref();
                density.map_or(0.0, |density| density.interpolated(*point))
            };
            let densities: Vec<f64> = points.iter().map(around).collect();
            let (least, greatest) = densities
                .iter()
                .fold((f64::INFINITY, 0.0f64), |(least, greatest), density| {
                    (least.min(*density), greatest.max(*density))
                });
            let color = |density: &f64| {
                bgra(palette::spectral(
                    1.0 - (density - least) / (greatest - least),
                ))
            };
            let dots = points.iter().copied().zip(densities.iter().map(color));
            let look = || Look::Colored(Arc::new(Levels::flat(dots)), mean_color);
            Ok(Data::of(&points, look))
        },
        cx,
    )
}

/// Opens the page with the t-SNE of the ROOTS corpus, each text a dot in the color of its language.
///
/// The points are Christopher Akiki's `roots-tsne-data` on Hugging Face,
/// under Apache-2.0. They are too many for the repository, so the page
/// reads the file that `just roots-data` writes. `GALLERY_ROOTS` names
/// another file. The nine largest languages have a color each.
pub fn open_roots(cx: &mut App) -> AnyView {
    opened(roots, cx)
}

/// How many groups have a color of their own. The others share the last color of the palette.
const COLORED_GROUPS: usize = 9;

fn roots() -> Result<Data, String> {
    let named = env::var_os("GALLERY_ROOTS").map(PathBuf::from);
    let path = named.unwrap_or_else(|| PathBuf::from("data/roots-tsne.bin"));
    let missing = |_| {
        // An empty name leaves the points out, as the screenshots do.
        let place = path.to_str().filter(|path| !path.is_empty());
        let place = place.map_or(String::new(), |path| format!(" at {path}"));
        format!("No points{place}. Run `just roots-data` to download them.")
    };
    let bytes = fs::read(&path).map_err(missing)?;
    let names = fs::read_to_string(path.with_extension("languages.txt")).map_err(missing)?;
    let names: Vec<String> = names.lines().map(str::to_owned).collect();

    // The file holds a count, then that many x, y and group numbers, each kind in a row.
    let damaged = || format!("{} is not a file of points.", path.display());
    let (count, rest) = bytes.split_first_chunk::<4>().ok_or_else(damaged)?;
    let count = u32::from_le_bytes(*count) as usize;
    if rest.len() != 9 * count {
        return Err(damaged());
    }
    let (xs, rest) = rest.split_at(4 * count);
    let (ys, of_point) = rest.split_at(4 * count);
    let numbers = |bytes: &[u8]| {
        let numbers = bytes.as_chunks::<4>().0.iter();
        numbers
            .map(|number| f64::from(f32::from_le_bytes(*number)))
            .collect::<Vec<f64>>()
    };
    let points: Vec<(f64, f64)> = numbers(xs).into_iter().zip(numbers(ys)).collect();

    let colors: Vec<[u8; 4]> = Theme::default().palette.into_iter().map(bgra).collect();
    let color = |group: &u8| colors[usize::from(*group).min(COLORED_GROUPS)];
    let dots = points.iter().copied().zip(of_point.iter().map(color));
    let look = || Look::Colored(Arc::new(Levels::flat(dots)), top_color);
    let groups = Groups {
        names,
        of_point: of_point.to_vec(),
    };
    Ok(Data {
        groups: Some(Arc::new(groups)),
        ..Data::of(&points, look)
    })
}

/// Returns the color of the top dot of a crowd, the last one painted.
///
/// A crowd then shows what it shows when every point is painted. The most
/// common color would hide every point of another group among many.
fn top_color(colors: &[[u8; 4]]) -> [u8; 4] {
    colors[colors.len() - 1]
}

/// Returns the mean of `colors`, channel by channel.
fn mean_color(colors: &[[u8; 4]]) -> [u8; 4] {
    let sums = colors.iter().fold([0usize; 4], |sums, color| {
        std::array::from_fn(|channel| sums[channel] + usize::from(color[channel]))
    });
    sums.map(|sum| (sum / colors.len()) as u8)
}

/// Opens a page that shows what `make` returns, once it has run off the main thread.
fn opened(make: fn() -> Result<Data, String>, cx: &mut App) -> AnyView {
    cx.new(|cx| BenchmarkDotsExample {
        data: None,
        problem: None,
        _making: cx.spawn(async move |page, cx| {
            let timed = async move {
                let started = Instant::now();
                let made = make();
                if let (true, Ok(data)) = (logs(), &made) {
                    let took = started.elapsed().as_secs_f64() * 1000.0;
                    eprintln!("made {} points in {took:.1} ms", data.points.len());
                }
                made
            };
            let made = cx.background_executor().spawn(timed).await;
            page.update(cx, |page: &mut BenchmarkDotsExample, cx| {
                match made {
                    Ok(data) => {
                        // The first picture does not wait for the levels of detail.
                        let flat = data.clone();
                        page.leveling = Some(cx.spawn(async move |page, cx| {
                            let leveled = cx.background_executor().spawn(async move {
                                let started = Instant::now();
                                let leveled = flat.leveled();
                                if logs() {
                                    let took = started.elapsed().as_secs_f64() * 1000.0;
                                    let points = leveled.points.len();
                                    eprintln!("made the levels of {points} points in {took:.1} ms");
                                }
                                leveled
                            });
                            let leveled = leveled.await;
                            page.update(cx, |page, cx| {
                                page.data = Some(leveled);
                                cx.notify();
                            })
                            .ok();
                        }));
                        page.data = Some(data);
                    }
                    Err(problem) => page.problem = Some(problem),
                }
                cx.notify();
            })
            .ok();
        }),
        leveling: None,
        zoom: PlaneZoom::IDENTITY,
        refining: Refining::default(),
        shown: Rc::default(),
        lasso: None,
        selection: None,
        selecting: None,
        picked: Rc::default(),
    })
    .into()
}

impl BenchmarkDotsExample {
    /// Follows a lasso drawn with shift held, and selects the points inside it at the release.
    fn lassoed(&mut self, (over_data, drag): &Lassoed, _: &mut Window, cx: &mut Context<Self>) {
        if !drag.pressed_with.shift {
            return;
        }
        self.lasso = (!drag.ended).then(|| drag.lasso.clone());
        cx.notify();
        let (true, Some(data)) = (drag.ended, self.data.clone()) else {
            return;
        };
        let over_data = over_data.clone();
        self.selecting = Some(cx.spawn(async move |page, cx| {
            let select = async move { Selection::inside(&over_data, &data) };
            let selection = cx.background_executor().spawn(select).await;
            page.update(cx, |page, cx| {
                page.selection = selection.map(Arc::new);
                page.picked.replace(Shown::default());
                page.refining.outdate();
                cx.notify();
            })
            .ok();
        }));
    }
}

impl Data {
    /// Returns dots in the theme's first color, each this opaque.
    fn plain(points: &[(f64, f64)], opacity: f32) -> Self {
        let color = bgra(Theme::default().palette[0].opacity(opacity));
        Self::of(points, || Look::Plain {
            color,
            dots: Arc::new(Levels::flat(points.iter().map(|point| (*point, 1.0)))),
            counts: Arc::default(),
        })
    }

    /// Returns the data of `points` with the look that `look` returns. The hover grid is made on another thread meanwhile.
    fn of(points: &[(f64, f64)], look: impl FnOnce() -> Look) -> Self {
        let grid = || PointGrid::new(points.iter().copied(), grid_side(points.len()));
        let (grid, look) = thread::scope(|scope| {
            let grid = scope.spawn(grid);
            let look = look();
            (grid.join().expect("the grid does not panic"), look)
        });
        let widened = |extent: (f64, f64), value: f64| (extent.0.min(value), extent.1.max(value));
        let nothing = (f64::INFINITY, f64::NEG_INFINITY);
        let extent = points.iter().fold((nothing, nothing), |(x, y), point| {
            (widened(x, point.0), widened(y, point.1))
        });
        Self {
            points: points.into(),
            grid: Arc::new(grid),
            extent,
            look,
            groups: None,
        }
    }

    /// Returns the data with levels of detail for its dots. This takes seconds for millions of points.
    fn leveled(self) -> Self {
        let look = match self.look {
            Look::Plain {
                color,
                dots,
                counts,
            } => Look::Plain {
                color,
                dots: Arc::new((*dots).clone().leveled()),
                counts,
            },
            Look::Colored(dots, merged) => {
                Look::Colored(Arc::new((*dots).clone().leveled(merged)), merged)
            }
        };
        Self { look, ..self }
    }

    /// Returns the x and y scales of a plot of `size` under `zoom`.
    fn scales(&self, zoom: PlaneZoom, size: (f64, f64)) -> (scale::Linear, scale::Linear) {
        let ((left, right), (bottom, top)) = self.extent;
        let (across, down) = ((0.0, size.0), (size.1, 0.0));
        let whole_x = scale::Linear::new([left, right], across).nice();
        let whole_y = scale::Linear::new([bottom, top], down).nice();
        let (left, right) = zoom.x.rescale(&whole_x);
        let (bottom, top) = zoom.y.rescale(&whole_y);
        (
            scale::Linear::new([left, right], across),
            scale::Linear::new([bottom, top], down),
        )
    }

    /// Returns the indices of the points whose dots may reach into `shown`, an area of a plot with these scales.
    fn indices_near(&self, shown: Rect, x: &scale::Linear, y: &scale::Linear) -> Vec<usize> {
        let value = |across: f64, down: f64| Point::new(x.invert(across), y.invert(down));
        let area = Rect::from_points(value(shown.x0, shown.y0), value(shown.x1, shown.y1));
        self.grid.indices_near(area)
    }

    /// Returns the pixels of the dots that `view` shows, and those of the dots of `selection`.
    fn painted(&self, view: View, selection: Option<Arc<Selection>>) -> Built {
        let (x, y) = self.scales(view.zoom, view.size);
        let (columns, rows) = view.pixels();
        // The part of the data that the image's pixels span.
        let (shown, pixels) = (view.extent(), view.pixels_per_unit());
        let far = (
            shown.x0 + columns as f64 / pixels,
            shown.y0 + rows as f64 / pixels,
        );
        let over = Rect::new(
            x.invert(shown.x0),
            y.invert(shown.y0),
            x.invert(far.0),
            y.invert(far.1),
        );
        let radius = radius(view.zoom) * pixels;
        let picked = selection.map(|selection| {
            let painting = selection.look.painted((columns, rows), over, radius);
            (selection, painting)
        });
        Built {
            view,
            dots: self.look.painted((columns, rows), over, radius),
            picked,
        }
    }
}

/// Returns how many cells a side the hover grid of so many points has: about 16 points to a cell.
///
/// With 256 a side, a cell of 20,000,000 points held 300 on average and
/// thousands where they crowd, and a pointer move cost 6 to 48 ms.
fn grid_side(points: usize) -> usize {
    ((points as f64 / 16.0).sqrt() as usize).clamp(256, 2048)
}

/// Returns the radius of a dot. Dots grow as the view closes in, up to a size that is easy to point at.
fn radius(zoom: PlaneZoom) -> f64 {
    // The square root of the zoom, taken as the mean of the two axes.
    (0.75 * (zoom.x.scale * zoom.y.scale).powf(0.25)).clamp(0.75, 3.0)
}

impl Render for BenchmarkDotsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (data, zoom) = (self.data.clone(), self.zoom);
        let waiting = self.problem.clone().unwrap_or("Making the points".into());
        let legend = data
            .as_ref()
            .and_then(|data| data.groups.clone())
            .map(|groups| {
                let colors = Theme::default().palette;
                let named = groups.names.iter().take(COLORED_GROUPS).cloned();
                let others = (groups.names.len() > COLORED_GROUPS).then(|| "other".to_owned());
                Legend::new(named.chain(others).zip(colors)).pt_4().pl_16()
            });
        let newest = self.shown.borrow().newest();
        if let (Some(data), Some(view)) =
            (data.clone(), self.refining.next(zoom, Marks::Fixed, newest))
        {
            let selection = self.selection.clone();
            let build = move || data.painted(view, selection);
            self.refining
                .aim(view, cx, |page| &mut page.refining, build);
        }
        let (seen, built) = (self.refining.seen(), self.refining.built());
        let (shown, picked) = (self.shown.clone(), self.picked.clone());
        let (lasso, selection) = (self.lasso.clone(), self.selection.clone());
        let on_lasso = cx.listener(Self::lassoed);
        let on_zoom: OnZoom = Rc::new(cx.listener(|this, next: &PlaneZoom, _, cx| {
            this.zoom = PlaneZoom {
                x: next.x.limited(this.zoom.x, 0.5, 400.0),
                y: next.y.limited(this.zoom.y, 0.5, 400.0),
            };
            cx.notify();
        }));
        let dots = chart(move |frame| {
            on_zoom_by_axis(frame, MARGIN, zoom, &on_zoom);
            let mut plot = frame.inset(MARGIN);
            let Some(data) = &data else {
                plot.draw(Label::new(waiting.clone()).at(plot.center()).centered());
                return;
            };
            let size = (plot.width(), plot.height());
            let view = View {
                zoom,
                size,
                scale_factor: plot.scale_factor(),
                marks: Marks::Fixed,
                draft: false,
            };
            seen.set(Some((size, view.scale_factor)));
            let (x, y) = data.scales(zoom, size);
            let orange = plot.theme().palette[2];

            plot.draw(grid::rows(&y));
            plot.draw(grid::columns(&x));
            plot.draw(axis::bottom(&x));
            plot.draw(axis::left(&y));

            // The first frame has nothing to stretch, so it waits for its image.
            let mut shown = shown.borrow_mut();
            let first = || shown.is_empty().then(|| data.painted(view, None));
            if let Some(built) = built.take().or_else(first) {
                shown.take(built.view, plot.rasterized(built.dots));
                let current = |of: &Arc<Selection>| {
                    let selection = selection.as_ref();
                    selection.is_some_and(|selection| Arc::ptr_eq(selection, of))
                };
                if let Some((_, painting)) = built.picked.filter(|(of, _)| current(of)) {
                    let image = plot.rasterized(painting);
                    picked.borrow_mut().take(built.view, image);
                }
            }
            shown.draw(&mut plot, zoom);
            let hint = match &selection {
                Some(selection) => {
                    let veil = plot.theme().surface.opacity(0.6);
                    plot.fill(Rect::new(0.0, 0.0, size.0, size.1), veil);
                    picked.borrow().draw(&mut plot, zoom);
                    let count: Format = ",".parse().expect("a valid specifier");
                    let count = count.text(selection.count as f64);
                    format!("{count} selected. Shift-click clears.")
                }
                None => "Shift-drag draws a lasso".to_owned(),
            };
            plot.draw(Label::new(hint).size(11.0).at((0.0, -10.0)));
            plot.on_lasso(lasso.as_ref(), move |drag, window, cx| {
                let over_data = |corner: Point| Point::new(x.invert(corner.x), y.invert(corner.y));
                on_lasso(&(drag.lasso.mapped(over_data), drag.clone()), window, cx);
            });
            let Some(pointer) = plot.pointer() else {
                return;
            };
            // Near first: where dots crowd, the one under the pointer is found among a few.
            let reaches = [
                HOVER_REACH / 8.0,
                HOVER_REACH / 4.0,
                HOVER_REACH / 2.0,
                HOVER_REACH,
            ];
            let hovered = reaches.into_iter().find_map(|reach| {
                let near = Rect::from_center_size(pointer, (2.0 * reach, 2.0 * reach));
                let indices = data.indices_near(near, &x, &y);
                let place = |index: &usize| {
                    let point = data.points[*index];
                    Point::new(x.at(point.0), y.at(point.1))
                };
                let dots: Vec<Point> = indices.iter().map(place).collect();
                let nearest = nearest_point(&dots, pointer, reach)?;
                Some((indices[nearest], dots[nearest]))
            });
            let hovered = hovered.filter(|(_, dot)| {
                (0.0..=size.0).contains(&dot.x) && (0.0..=size.1).contains(&dot.y)
            });
            if let Some((index, dot)) = hovered {
                plot.fill(Circle::new(dot, radius(zoom).max(2.0) * 2.0), orange);
                let (x, y) = data.points[index];
                let group = data.groups.as_ref().map(|groups| {
                    let group = usize::from(groups.of_point[index]);
                    format!("{}  ", groups.names[group])
                });
                let group = group.unwrap_or_default();
                plot.tooltip(dot, format!("{group}x {x:.2}  y {y:.2}"));
            }
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .children(legend)
            .child(dots.flex_1())
    }
}
