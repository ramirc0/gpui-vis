//! A sunburst of the Flare classes by size: a partition read as angle and radius.
//! The pointer picks out a ring segment and the packages that hold it.

use std::{f64::consts::TAU, rc::Rc};

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{
    Label, chart,
    format::Format,
    hierarchy::{Hierarchy, Partition},
    shape::Sector,
};

use crate::data::{Package, flare};

struct PartitionExample {
    flare: Rc<Package>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| PartitionExample { flare: flare() }).into()
}

impl Render for PartitionExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let flare = self.flare.clone();
        chart(move |frame| {
            let radius = frame.width().min(frame.height()) / 2.0 - 16.0;
            let mut sunburst = frame.translated(frame.center());
            let palette = sunburst.theme().palette.clone();
            let hierarchy = Hierarchy::new(&*flare, |package| &package.children)
                .sum(|package| package.size)
                .sort(|a, b| b.value().total_cmp(&a.value()));
            // x is an angle and y is a radius.
            let rects = Partition::new((TAU, radius)).rects(&hierarchy);
            let hovered = sunburst.pointer().and_then(|pointer| {
                let angle = pointer.x.atan2(-pointer.y).rem_euclid(TAU);
                let distance = pointer.to_vec2().hypot();
                hierarchy.nodes().skip(1).find(|node| {
                    let rect = rects[node.index()];
                    (rect.x0..rect.x1).contains(&angle) && (rect.y0..rect.y1).contains(&distance)
                })
            });

            for node in hierarchy.nodes().skip(1) {
                let rect = rects[node.index()];
                let is_lit =
                    hovered.is_none_or(|hovered| hovered.ancestors().any(|above| above == node));
                let sector = Sector::new(rect.y0 + 1.0, rect.y1, rect.x0, rect.x1)
                    .pad_angle(0.004)
                    .pad_radius(radius / 2.0);
                let color = palette[node.data().group % palette.len()];
                let depth_fade = 1.0 - 0.15 * (node.depth() as f32 - 1.0);
                let opacity = if is_lit {
                    depth_fade
                } else {
                    0.25 * depth_fade
                };
                sunburst.fill(sector.path(), color.opacity(opacity));
            }
            let shown = hovered.unwrap_or(hierarchy.root());
            let bytes: Format = ",".parse().expect("a valid specifier");
            let name = Label::new(shown.data().name).size(14.0);
            sunburst.draw(name.at((0.0, -9.0)).centered());
            sunburst.draw(
                Label::new(bytes.text(shown.value()))
                    .at((0.0, 10.0))
                    .centered(),
            );
        })
    }
}
