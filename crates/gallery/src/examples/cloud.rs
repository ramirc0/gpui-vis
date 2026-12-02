//! A word cloud of the largest Flare classes, sized by bytes and colored by package. The word under the pointer shows its size.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Label, Margin, chart,
    cloud::{Cloud, Spiral},
    format::Format,
    scale,
};

use crate::data::{Package, flare};

const MARGIN: Margin = Margin {
    top: 16.0,
    right: 16.0,
    bottom: 16.0,
    left: 16.0,
};
const WORDS: usize = 90;

struct CloudExample {
    /// The largest classes, largest first.
    classes: Rc<[Package]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let mut classes = Vec::new();
    collect_classes(&flare(), &mut classes);
    classes.sort_by(|a, b| b.size.total_cmp(&a.size));
    classes.truncate(WORDS);
    cx.new(|_| CloudExample {
        classes: classes.into(),
    })
    .into()
}

fn collect_classes(package: &Package, classes: &mut Vec<Package>) {
    if package.children.is_empty() {
        classes.push(Package {
            children: Vec::new(),
            ..*package
        });
    }
    for child in &package.children {
        collect_classes(child, classes);
    }
}

impl Render for CloudExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let classes = self.classes.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let palette = plot.theme().palette.clone();
            let font_size = scale::Pow::sqrt(classes.iter().map(|class| class.size), (11.0, 46.0));
            let sizes: Vec<(f64, f64)> = classes
                .iter()
                .map(|class| {
                    let size = font_size.at(class.size);
                    (plot.text_width(class.name, size), size)
                })
                .collect();
            let size = (plot.width(), plot.height());
            // A pointer move needs the same layout again.
            let rects = plot.kept((size, sizes.clone()), |_| {
                Cloud::new(size)
                    .spiral(Spiral::Rectangular)
                    .padding(1.5)
                    .rects(sizes)
            });
            let pointer = plot.pointer();
            let hovered = pointer.and_then(|pointer| {
                rects
                    .iter()
                    .position(|rect| rect.is_some_and(|rect| rect.contains(pointer)))
            });

            for (word, (class, rect)) in classes.iter().zip(&rects).enumerate() {
                let Some(rect) = rect else {
                    continue;
                };
                let is_lit = hovered.is_none_or(|hovered| hovered == word);
                let color = palette[class.group % palette.len()];
                let name = Label::new(class.name)
                    .size(rect.height())
                    .color(color.opacity(if is_lit { 1.0 } else { 0.35 }));
                plot.draw(name.at(rect.center()).centered());
            }
            if let Some(word) = hovered
                && let Some(rect) = rects[word]
            {
                let bytes: Format = ".3~s".parse().expect("a valid specifier");
                let size = bytes.text(classes[word].size);
                plot.tooltip(
                    (rect.center().x, rect.y0),
                    format!("{}: {size}B", classes[word].name),
                );
            }
        })
    }
}
