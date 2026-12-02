//! Circles of the Flare classes by size, nested in their packages. The circle under the pointer is outlined and named.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window, white};
use gpui_vis::{
    Label, Margin, Shape, Stroke, chart,
    format::Format,
    hierarchy::{Hierarchy, Pack},
};

use crate::data::{Package, flare};

const MARGIN: Margin = Margin {
    top: 12.0,
    right: 12.0,
    bottom: 12.0,
    left: 12.0,
};
/// The width a label is taken to need for each character, in pixels.
const CHARACTER_WIDTH: f64 = 6.5;

struct PackExample {
    flare: Rc<Package>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| PackExample { flare: flare() }).into()
}

impl Render for PackExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let flare = self.flare.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let (palette, text) = (plot.theme().palette.clone(), plot.theme().text);
            let hierarchy = Hierarchy::new(&*flare, |package| &package.children)
                .sum(|package| package.size)
                .sort(|a, b| b.value().total_cmp(&a.value()));
            let circles = Pack::new((plot.width(), plot.height()))
                .padding(3.0)
                .circles(&hierarchy);
            // Children come after their parents, so the last hit is the deepest.
            let hovered = plot.pointer().and_then(|pointer| {
                (0..circles.len())
                    .rev()
                    .find(|&index| circles[index].contains(pointer))
            });

            for node in hierarchy.nodes() {
                let (circle, package) = (circles[node.index()], node.data());
                let color = palette[package.group % palette.len()];
                if node.height() > 0 {
                    plot.fill(circle, text.opacity(0.06));
                    continue;
                }
                plot.fill(circle, color.opacity(0.85));
                let label_width = package.name.len() as f64 * CHARACTER_WIDTH;
                if label_width < 2.0 * circle.radius - 6.0 {
                    let name = Label::new(package.name).color(white());
                    plot.draw(name.at(circle.center).centered());
                }
            }
            if let Some(index) = hovered {
                let (node, circle) = (hierarchy.node(index), circles[index]);
                plot.stroke(circle, Stroke::new(text).width(1.5));
                let mut names: Vec<&str> = node.ancestors().map(|node| node.data().name).collect();
                names.reverse();
                let bytes: Format = ",".parse().expect("a valid specifier");
                let tip = format!("{}  {}", names.join("."), bytes.text(node.value()));
                plot.tooltip(circle.center - (0.0, circle.radius), tip);
            }
        })
    }
}
