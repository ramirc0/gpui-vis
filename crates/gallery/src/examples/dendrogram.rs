//! A dendrogram of one Flare package. Every class sits on the right edge.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Circle, Label, Margin, Point, Stroke, chart,
    hierarchy::{Cluster, Hierarchy},
    shape::{Link, link},
};

use crate::data::{Package, flare};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 130.0,
    bottom: 16.0,
    left: 48.0,
};

struct DendrogramExample {
    flare: Rc<Package>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| DendrogramExample { flare: flare() }).into()
}

impl Render for DendrogramExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let flare = self.flare.clone();
        chart(move |frame| {
            let Some(util) = flare.child("util") else {
                return;
            };
            let mut plot = frame.inset(MARGIN);
            let (green, gray) = (plot.theme().palette[4], plot.theme().axis);
            let hierarchy = Hierarchy::new(util, |package| &package.children)
                .sort(|a, b| a.height().cmp(&b.height()));
            // The layout grows downward. Turned, the leaves line up on the right.
            let points = Cluster::new((plot.height(), plot.width())).points(&hierarchy);
            let position = |index: usize| Point::new(points[index].y, points[index].x);

            for (parent, child) in hierarchy.root().links() {
                let edge = link(
                    position(parent.index()),
                    position(child.index()),
                    Link::StepHorizontal { at: 0.0 },
                );
                plot.stroke(edge, Stroke::new(gray).width(1.5));
            }
            for node in hierarchy.nodes() {
                let point = position(node.index());
                plot.fill(Circle::new(point, 3.0), green);
                let name = Label::new(node.data().name);
                if node.height() == 0 {
                    plot.draw(name.at(point + (8.0, 0.0)));
                } else {
                    plot.draw(name.at(point + (-6.0, -6.0)).above().left_of());
                }
            }
        })
    }
}
