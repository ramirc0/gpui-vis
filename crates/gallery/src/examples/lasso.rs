//! Two views of 100,000 points along the Rössler attractor, from above and from the side. A lasso drawn in either selects the same points in both.

use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{
    Label, Margin, Point, PointGrid, axis, chart,
    format::Format,
    lasso::{Lasso, LassoDrag},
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

/// The points as one view sees them, with a grid to find them by.
struct View {
    seen: Rc<[(f64, f64)]>,
    grid: PointGrid,
}

struct LassoExample {
    views: [View; 2],
    selected: Rc<[bool]>,
    selected_count: usize,
    /// Counts the selections, so that a chart knows when its image is stale.
    selection: usize,
    /// The lasso being drawn, with its view.
    drawn: Option<(usize, Lasso)>,
}

/// A lasso from one view: the view, the lasso over its data, and the drag in pixels.
type Lassoed = (usize, Lasso, LassoDrag);

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let points = roessler_trajectory(POINTS);
    let views = VIEWS.map(|(axes, _)| {
        let seen: Rc<[(f64, f64)]> = points
            .iter()
            .map(|point| (point[axes[0]], point[axes[1]]))
            .collect();
        let grid = PointGrid::new(seen.iter().copied(), 128);
        View { seen, grid }
    });
    cx.new(|_| LassoExample {
        views,
        selected: vec![false; POINTS].into(),
        selected_count: 0,
        selection: 0,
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
        let View { seen, grid } = &self.views[*view];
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

    fn plot(&self, view: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (seen, names) = (self.views[view].seen.clone(), VIEWS[view].1);
        let (selected, selection) = (self.selected.clone(), self.selection);
        let selected_count = self.selected_count;
        let drawn = self.drawn.clone().filter(|(drawn_in, _)| *drawn_in == view);
        let on_lasso = cx.listener(Self::select);
        let plot = chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let x = scale::Linear::new(DOMAIN, plot.x_range());
            let y = scale::Linear::new(DOMAIN, plot.y_range());
            let (plain, picked) = (plot.theme().palette[0], plot.theme().palette[1]);
            let rest = plot.theme().text.opacity(0.18);

            let made_for = (plot.width(), plot.height(), plot.scale_factor(), selection);
            let dots = plot.kept((made_for, plain), |plot| {
                let color = |index: usize| match (selected_count, selected[index]) {
                    (0, _) => plain,
                    (_, true) => picked,
                    (_, false) => rest,
                };
                // The selected dots come last, so they lie on top.
                let order = (0..POINTS).filter(|index| !selected[*index]);
                let order = order.chain((0..POINTS).filter(|index| selected[*index]));
                let dots = order.map(|index| {
                    let center = (x.at(seen[index].0), y.at(seen[index].1));
                    (center, color(index))
                });
                plot.rasterized_colored_dots(dots, DOT_RADIUS)
            });
            plot.draw(&dots);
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
        div()
            .size_full()
            .flex()
            .child(self.plot(0, cx))
            .child(self.plot(1, cx))
    }
}
