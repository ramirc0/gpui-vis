//! A Voronoi diagram. The cell under the pointer and its neighbors light up.

use std::rc::Rc;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Margin, Point, Rect, Stroke, chart, delaunay::Delaunay};

use crate::data::scattered_points;

const MARGIN: Margin = Margin {
    top: 24.0,
    right: 24.0,
    bottom: 24.0,
    left: 24.0,
};

struct VoronoiExample {
    sites: Rc<[(f64, f64)]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| VoronoiExample {
        sites: scattered_points(80),
    })
    .into()
}

impl Render for VoronoiExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sites = self.sites.clone();
        chart(move |frame| {
            let mut plot = frame.inset(MARGIN);
            let (width, height) = (plot.width(), plot.height());
            let placed = sites
                .iter()
                .map(|site| Point::new(site.0 * width, site.1 * height));
            let delaunay = Delaunay::new(placed);
            let voronoi = delaunay.voronoi(Rect::new(0.0, 0.0, width, height));
            let (blue, orange) = (plot.theme().palette[0], plot.theme().palette[2]);
            let (edge, dot) = (plot.theme().axis, plot.theme().text);

            let hovered = plot.pointer().and_then(|pointer| delaunay.find(pointer));
            if let Some(index) = hovered {
                for neighbor in voronoi.neighbors(index) {
                    if let Some(cell) = voronoi.cell(neighbor) {
                        plot.fill(cell, blue.opacity(0.25));
                    }
                }
                if let Some(cell) = voronoi.cell(index) {
                    plot.fill(cell, orange.opacity(0.6));
                }
            }
            plot.stroke(voronoi.path(), edge);
            plot.stroke(Rect::new(0.0, 0.0, width, height), edge);
            if let Some(index) = hovered {
                for neighbor in delaunay.neighbors(index) {
                    let link =
                        gpui_vis::Line::new(delaunay.points()[index], delaunay.points()[neighbor]);
                    plot.stroke(link, Stroke::new(dot).dashed(3.0, 3.0));
                }
            }
            for site in delaunay.points() {
                plot.fill(Circle::new(*site, 2.5), dot);
            }
        })
    }
}
