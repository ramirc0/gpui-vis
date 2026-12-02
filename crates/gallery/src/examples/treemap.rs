//! A treemap of the Flare classes by size, colored by package. The class under the pointer is named in a tooltip.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window, white};
use gpui_vis::{
    Label, Margin, chart,
    format::Format,
    hierarchy::{Hierarchy, Treemap},
};

use crate::data::{Package, flare};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 16.0,
    bottom: 16.0,
    left: 16.0,
};
/// The width a label is taken to need for each character, in pixels.
const CHARACTER_WIDTH: f64 = 6.5;

struct TreemapExample {
    flare: Rc<Package>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| TreemapExample { flare: flare() }).into()
}

impl Render for TreemapExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let flare = self.flare.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let palette = plot.theme().palette.clone();
            let hierarchy = Hierarchy::new(&*flare, |package| &package.children)
                .sum(|package| package.size)
                .sort(|a, b| b.value().total_cmp(&a.value()));
            let rects = Treemap::new((plot.width(), plot.height()))
                .padding_inner(1.0)
                .rounded()
                .rects(&hierarchy);
            let pointer = plot.pointer();

            for leaf in hierarchy.root().leaves() {
                let (rect, class) = (rects[leaf.index()], leaf.data());
                let is_hovered = pointer.is_some_and(|pointer| rect.contains(pointer));
                let color = palette[class.group % palette.len()];
                plot.fill(rect, color.opacity(if is_hovered { 1.0 } else { 0.8 }));
                let label_width = class.name.len() as f64 * CHARACTER_WIDTH;
                if label_width < rect.width() - 8.0 && rect.height() > 18.0 {
                    let name = Label::new(class.name).color(white());
                    plot.draw(name.at((rect.x0 + 4.0, rect.y0 + 10.0)));
                }
                if is_hovered {
                    let mut names: Vec<&str> =
                        leaf.ancestors().map(|node| node.data().name).collect();
                    names.reverse();
                    let bytes: Format = ",".parse().expect("a valid specifier");
                    let tip = format!("{}  {}", names.join("."), bytes.text(leaf.value()));
                    plot.tooltip((rect.center().x, rect.y0), tip);
                }
            }
        })
    }
}
