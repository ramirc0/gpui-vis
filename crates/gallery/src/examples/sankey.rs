//! A flow diagram of the United Kingdom's energy. The node under the pointer keeps its links bright.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Label, Margin, Stroke, chart, sankey::Sankey};

use crate::data::{Flows, energy};

const MARGIN: Margin = Margin {
    top: 12.0,
    right: 12.0,
    bottom: 12.0,
    left: 12.0,
};

struct SankeyExample {
    energy: Rc<Flows>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| SankeyExample { energy: energy() }).into()
}

impl Render for SankeyExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let energy = self.energy.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let (palette, text) = (plot.theme().palette.clone(), plot.theme().text);
            let layout = Sankey::new((plot.width(), plot.height()))
                .node_width(12.0)
                .node_padding(9.0);
            let Ok(graph) = layout.graph(energy.names.len(), energy.links.iter().copied()) else {
                return;
            };
            let hovered = plot.pointer().and_then(|pointer| {
                let is_under = |rect: gpui_vis::Rect| rect.inflate(3.0, 3.0).contains(pointer);
                graph.nodes.iter().position(|node| is_under(node.rect))
            });

            for link in &graph.links {
                let is_lit = hovered.is_none_or(|node| link.source == node || link.target == node);
                let color = palette[link.source % palette.len()];
                let stroke = Stroke::new(color.opacity(if is_lit { 0.45 } else { 0.08 }));
                plot.stroke(link.path(), stroke.width(link.width.max(1.0)));
            }
            for (index, node) in graph.nodes.iter().enumerate() {
                plot.fill(node.rect, palette[index % palette.len()]);
                let is_named = hovered.map_or(node.rect.height() > 11.0, |hovered| {
                    let joins = |link: &gpui_vis::sankey::Link| {
                        (link.source, link.target) == (hovered, index)
                            || (link.source, link.target) == (index, hovered)
                    };
                    hovered == index || graph.links.iter().any(joins)
                });
                if !is_named {
                    continue;
                }
                let name = Label::new(energy.names[index]).color(text).size(11.0);
                let middle = node.rect.center().y;
                if node.rect.x0 < plot.width() / 2.0 {
                    plot.draw(name.at((node.rect.x1 + 5.0, middle)));
                } else {
                    plot.draw(name.at((node.rect.x0 - 5.0, middle)).left_of());
                }
            }
            if let Some(index) = hovered {
                let node = graph.nodes[index];
                let tip = format!("{}  {:.0} TWh", energy.names[index], node.value);
                plot.tooltip((node.rect.center().x, node.rect.y0), tip);
            }
        })
    }
}
