//! Discs to drag around. The one picked up comes to the front.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Point, Stroke, chart};

use crate::data::scattered_points;

#[derive(Clone, Copy)]
struct Disc {
    /// Stays with the disc as the drawing order changes.
    id: usize,
    /// The center as fractions of the page's width and height.
    center: (f64, f64),
    radius: f64,
}

/// A disc's new place during a drag.
struct Moved {
    id: usize,
    center: (f64, f64),
    dropped: bool,
}

struct DragExample {
    /// In drawing order, the front disc last.
    discs: Vec<Disc>,
    held: Option<usize>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    let centers = scattered_points(12);
    let disc = |(id, center): (usize, &(f64, f64))| Disc {
        id,
        center: (0.1 + 0.8 * center.0, 0.1 + 0.8 * center.1),
        radius: 18.0 + 4.0 * (id % 5) as f64,
    };
    cx.new(|_| DragExample {
        discs: centers.iter().enumerate().map(disc).collect(),
        held: None,
    })
    .into()
}

impl Render for DragExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (discs, held) = (self.discs.clone(), self.held);
        let on_move = cx.listener(|this, moved: &Moved, _, cx| {
            let Some(index) = this.discs.iter().position(|disc| disc.id == moved.id) else {
                return;
            };
            let mut disc = this.discs.remove(index);
            disc.center = moved.center;
            this.discs.push(disc);
            this.held = (!moved.dropped).then_some(moved.id);
            cx.notify();
        });
        chart(move |frame| {
            let (width, height) = (frame.width(), frame.height());
            let placed: Vec<(Disc, Point)> = discs
                .iter()
                .map(|disc| {
                    let center = Point::new(disc.center.0 * width, disc.center.1 * height);
                    (*disc, center)
                })
                .collect();
            let palette = frame.theme().palette.clone();
            let outline = frame.theme().text;
            for (disc, center) in &placed {
                let shape = Circle::new(*center, disc.radius);
                frame.fill(shape, palette[disc.id % palette.len()].opacity(0.85));
                if held == Some(disc.id) {
                    frame.stroke(shape, Stroke::new(outline).width(2.0));
                }
            }
            frame.on_drag(move |drag, window, cx| {
                let under =
                    |(disc, center): &&(Disc, Point)| (drag.start - *center).hypot() <= disc.radius;
                let Some((disc, center)) = placed.iter().rev().find(under) else {
                    return;
                };
                let to = *center + (drag.current - drag.start);
                let moved = Moved {
                    id: disc.id,
                    center: (
                        to.x.clamp(disc.radius, width - disc.radius) / width,
                        to.y.clamp(disc.radius, height - disc.radius) / height,
                    ),
                    dropped: drag.ended,
                };
                on_move(&moved, window, cx);
            });
        })
    }
}
