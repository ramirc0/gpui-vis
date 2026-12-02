//! A donut of browser shares. The slice under the pointer grows and is named in the hole.

use std::{f64::consts::TAU, rc::Rc};

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
    white,
};
use gpui_vis::{Label, Legend, Theme, chart, scale, shape};

use crate::data::{BROWSERS, BrowserDay, browser_usage};

/// The width of the ring.
const THICKNESS: f64 = 70.0;
/// How far the slice under the pointer sticks out.
const LIFT: f64 = 8.0;

struct DonutExample {
    usage: Rc<[BrowserDay]>,
}

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| DonutExample {
        usage: browser_usage(),
    })
    .into()
}

impl Render for DonutExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let color = scale::Ordinal::new(BROWSERS, Theme::default().palette);
        let legend = Legend::new(color.entries()).vertical();
        let usage = self.usage.clone();
        let donut = chart(move |frame| {
            let Some(day) = usage.last() else { return };
            let radius = (frame.width().min(frame.height()) / 2.0 - 24.0).max(THICKNESS);
            let mut donut = frame.translated(frame.center());
            let slices = shape::Pie::new().pad_angle(0.01).slices(day.shares);
            let hovered = donut.pointer().and_then(|pointer| {
                let angle = pointer.x.atan2(-pointer.y).rem_euclid(TAU);
                let distance = pointer.to_vec2().hypot();
                let on_ring = distance >= radius - THICKNESS && distance <= radius;
                slices
                    .iter()
                    .find(|slice| on_ring && slice.start_angle <= angle && angle < slice.end_angle)
            });

            for slice in &slices {
                let lift = if hovered == Some(slice) { LIFT } else { 0.0 };
                let sector = slice
                    .sector(radius - THICKNESS, radius + lift)
                    .corner_radius(4.0);
                donut.fill(sector.path(), color[BROWSERS[slice.index]]);
                if slice.end_angle - slice.start_angle > 0.2 {
                    let share = Label::new(format!("{:.0}%", slice.value)).color(white());
                    donut.draw(share.at(sector.centroid()).centered());
                }
            }
            let (title, detail) = match hovered {
                Some(slice) => (BROWSERS[slice.index], format!("{:.2}%", slice.value)),
                None => ("Browsers", day.date.strftime("%B %-d, %Y").to_string()),
            };
            donut.draw(Label::new(title).size(16.0).at((0.0, -10.0)).centered());
            donut.draw(Label::new(detail).at((0.0, 12.0)).centered());
        });
        div()
            .relative()
            .size_full()
            .child(donut)
            .child(div().absolute().top_4().left_4().child(legend))
    }
}
