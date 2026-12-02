//! Two views of 100,000 points along the Rössler attractor, from above and from the side. A lasso drawn in either selects the same points in both.
//!
//! The outline follows the pointer on every frame. The images of a new
//! selection are made on a background thread and land a frame or two later.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use gpui::{
    AnyView, App, AppContext, Context, Hsla, IntoElement, ParentElement, Render, Styled, Task,
    Window, div,
};
use gpui_vis::{
    Label, Margin, Point, PointGrid, Raster, axis, chart,
    format::Format,
    lasso::{Lasso, LassoDrag},
    raster::{Painting, bgra},
    scale,
};

use crate::data::roessler_trajectory;

const MARGIN: Margin = Margin {
    top: 28.0,
    right: 16.0,
    bottom: 40.0,
    left: 48.0,
};
const POINTS: usize = 100_000;
const DOT_RADIUS: f64 = 1.0;
/// The axes of each view, as indices into a point, and their names.
const VIEWS: [([usize; 2], [&str; 2]); 2] = [([0, 1], ["x", "y"]), ([0, 2], ["x", "z"])];
/// Each scale's domain. The points span -1 to 1.
const DOMAIN: [f64; 2] = [-1.08, 1.08];

/// What an image of a plot is made for, apart from the selection.
#[derive(Clone, Copy, PartialEq)]
struct Canvas {
    size: (f64, f64),
    scale_factor: f64,
    /// The colors of a dot without a selection, of a selected dot, and of the others.
    colors: [Hsla; 3],
}

impl Canvas {
    /// Returns the image of `seen` in pixels, with the `selected` dots on top.
    fn painting(self, seen: &[(f64, f64)], selected: &[bool]) -> Painting {
        let pixels = |length: f64| (length * self.scale_factor).ceil() as usize;
        let x = scale::Linear::new(DOMAIN, (0.0, self.size.0 * self.scale_factor));
        let y = scale::Linear::new(DOMAIN, (self.size.1 * self.scale_factor, 0.0));
        let [plain, picked, rest] = self.colors.map(bgra);
        let any = selected.contains(&true);
        let dot = |index: usize| {
            let color = match (any, selected[index]) {
                (false, _) => plain,
                (true, true) => picked,
                (true, false) => rest,
            };
            ((x.at(seen[index].0), y.at(seen[index].1)), color)
        };
        let order = (0..seen.len()).filter(|index| !selected[*index]);
        let order = order.chain((0..seen.len()).filter(|index| selected[*index]));
        let mut painting = Painting::new(pixels(self.size.0), pixels(self.size.1));
        painting.add_discs(order.map(dot), DOT_RADIUS * self.scale_factor);
        painting.finished()
    }
}

/// The points as one view sees them, and the view's image.
struct View {
    seen: Arc<[(f64, f64)]>,
    /// Finds the points by where this view sees them.
    grid: PointGrid,
    /// What the chart's closure last drew into.
    canvas: Rc<Cell<Option<Canvas>>>,
    /// An image from the background thread, until the chart's closure takes it.
    painted: Rc<RefCell<Option<(Canvas, Painting)>>>,
    shown: Rc<RefCell<Option<(Canvas, Raster)>>>,
}

struct LassoExample {
    views: [View; 2],
    selected: Arc<[bool]>,
    selected_count: usize,
    /// Counts the selections.
    selection: usize,
    /// The selection that the last background build was started for.
    painting_for: usize,
    painting: Option<Task<()>>,
    /// The lasso being drawn, with its view.
    drawn: Option<(usize, Lasso)>,
}

/// A lasso from one view: the view, the lasso over its data, and the drag in pixels.
type Lassoed = (usize, Lasso, LassoDrag);

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let points = roessler_trajectory(POINTS);
    let views = VIEWS.map(|(axes, _)| {
        let seen: Arc<[(f64, f64)]> = points
            .iter()
            .map(|point| (point[axes[0]], point[axes[1]]))
            .collect();
        View {
            grid: PointGrid::new(seen.iter().copied(), 128),
            seen,
            canvas: Rc::default(),
            painted: Rc::default(),
            shown: Rc::default(),
        }
    });
    cx.new(|_| LassoExample {
        views,
        selected: vec![false; POINTS].into(),
        selected_count: 0,
        selection: 0,
        painting_for: 0,
        painting: None,
        drawn: None,
    })
    .into()
}

impl LassoExample {
    fn select(
        &mut self,
        (view, over_data, drag): &Lassoed,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let View { seen, grid, .. } = &self.views[*view];
        let inside = over_data.indices_inside(grid, seen);
        let mut selected = vec![false; POINTS];
        for index in &inside {
            selected[*index] = true;
        }
        self.selected = selected.into();
        self.selected_count = inside.len();
        self.selection += 1;
        self.drawn = (!drag.ended).then(|| (*view, drag.lasso.clone()));
        cx.notify();
    }

    /// Starts the images of the current selection on a background thread, unless a build is under way.
    ///
    /// When a build lands, the page is drawn again and the selection of that moment gets its build.
    fn paint_selection(&mut self, cx: &mut Context<Self>) {
        let canvases = [0, 1].map(|view| self.views[view].canvas.get());
        let [Some(first), Some(second)] = canvases else {
            return;
        };
        if self.painting.is_some() || self.painting_for == self.selection {
            return;
        }
        self.painting_for = self.selection;
        let seen = [0, 1].map(|view| self.views[view].seen.clone());
        let selected = self.selected.clone();
        self.painting = Some(cx.spawn(async move |page, cx| {
            let paint = async move {
                [first, second]
                    .into_iter()
                    .zip(seen)
                    .map(|(canvas, seen)| (canvas, canvas.painting(&seen, &selected)))
                    .collect::<Vec<_>>()
            };
            let painted = cx.background_executor().spawn(paint).await;
            page.update(cx, |page, cx| {
                for (view, painted) in page.views.iter().zip(painted) {
                    view.painted.replace(Some(painted));
                }
                page.painting = None;
                cx.notify();
            })
            .ok();
        }));
    }

    fn plot(&self, view: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let View {
            seen,
            canvas,
            painted,
            shown,
            ..
        } = &self.views[view];
        let (seen, canvas) = (seen.clone(), canvas.clone());
        let (painted, shown) = (painted.clone(), shown.clone());
        let (selected, selected_count) = (self.selected.clone(), self.selected_count);
        let names = VIEWS[view].1;
        let drawn = self.drawn.clone().filter(|(drawn_in, _)| *drawn_in == view);
        let on_lasso = cx.listener(Self::select);
        let plot = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let x = scale::Linear::new(DOMAIN, plot.x_range());
            let y = scale::Linear::new(DOMAIN, plot.y_range());
            let theme = plot.theme();
            let now = Canvas {
                size: (plot.width(), plot.height()),
                scale_factor: plot.scale_factor(),
                colors: [theme.palette[0], theme.palette[1], theme.text.opacity(0.18)],
            };
            canvas.set(Some(now));

            let fits = |made_for: &Canvas| *made_for == now;
            if let Some((_, painting)) = painted.take().filter(|(made_for, _)| fits(made_for)) {
                shown.replace(Some((now, plot.rasterized(painting))));
            }
            if !shown
                .borrow()
                .as_ref()
                .is_some_and(|(made_for, _)| fits(made_for))
            {
                // The first image, or one for a new size: made here, so the plot is never bare.
                let painting = now.painting(&seen, &selected);
                shown.replace(Some((now, plot.rasterized(painting))));
            }
            if let Some((_, dots)) = shown.borrow().as_ref() {
                plot.draw(dots);
            }
            plot.draw(axis::bottom(&x).ticks(5).title(names[0]));
            plot.draw(axis::left(&y).ticks(5).title(names[1]));

            let count: Format = ",".parse().expect("a valid specifier");
            let summary = match selected_count {
                0 => "Drag to draw a lasso".to_string(),
                _ => format!("{} selected", count.text(selected_count as f64)),
            };
            plot.draw(Label::new(summary).at((0.0, -10.0)));

            plot.on_lasso(
                drawn.as_ref().map(|(_, lasso)| lasso),
                move |drag, window, cx| {
                    let over_data =
                        |corner: Point| Point::new(x.invert(corner.x), y.invert(corner.y));
                    let lassoed = (view, drag.lasso.mapped(over_data), drag.clone());
                    on_lasso(&lassoed, window, cx);
                },
            );
        });
        div().flex_1().min_w_0().h_full().child(plot.id(view))
    }
}

impl Render for LassoExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.paint_selection(cx);
        div()
            .size_full()
            .flex()
            .child(self.plot(0, cx))
            .child(self.plot(1, cx))
    }
}
