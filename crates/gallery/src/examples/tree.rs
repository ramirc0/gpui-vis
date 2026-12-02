//! A tidy tree of one Flare package, growing to the right.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Circle, Label, Margin, Point, Stroke, chart,
    hierarchy::{Hierarchy, Tree},
    shape::{Link, link},
};

use crate::data::{Package, flare};

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 170.0,
    bottom: 24.0,
    left: 72.0,
};

struct TreeExample {
    flare: Rc<Package>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| TreeExample { flare: flare() }).into()
}

impl Render for TreeExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let flare = self.flare.clone();
        chart(move |frame| {
            let Some(analytics) = flare.child("analytics") else {
                return;
            };
            let mut plot = frame.inset(MARGIN);
            let (blue, gray) = (plot.theme().palette[0], plot.theme().axis);
            let hierarchy = Hierarchy::new(analytics, |package| &package.children);
            // The layout grows downward. Turned, depth runs along x.
            let points = Tree::new((plot.height(), plot.width())).points(&hierarchy);
            let position = |index: usize| Point::new(points[index].y, points[index].x);

            for (parent, child) in hierarchy.root().links() {
                let edge = link(
                    position(parent.index()),
                    position(child.index()),
                    Link::Horizontal,
                );
                plot.stroke(edge, Stroke::new(gray).width(1.5));
            }
            for node in hierarchy.nodes() {
                let point = position(node.index());
                plot.fill(Circle::new(point, 4.0), blue);
                let name = Label::new(node.data().name);
                if node.height() == 0 {
                    plot.draw(name.at(point + (8.0, 0.0)));
                } else {
                    plot.draw(name.at(point + (0.0, -8.0)).above());
                }
            }
        })
    }
}
