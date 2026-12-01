//! A radar chart: one spoke for each trait and one closed line for each product.

use std::f64::consts::TAU;

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_vis::{Circle, Curve, Label, Legend, Line, Stroke, Swatch, Theme, chart, scale, shape};

use crate::data::{TRAITS, shoe_scores};

struct RadarExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| RadarExample).into()
}

impl Render for RadarExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let names = shoe_scores().map(|shoe| shoe.name);
        let legend = Legend::new(names.into_iter().zip(Theme::default().palette))
            .swatch(Swatch::Circle)
            .vertical();
        let radar = chart(|frame| {
            let center = frame.center().to_vec2();
            let outer = (frame.width().min(frame.height()) / 2.0 - 40.0).max(0.0);
            let radius = scale::Linear::new([0.0, 10.0], (0.0, outer));
            let angle = |spoke: usize| spoke as f64 / TRAITS.len() as f64 * TAU;
            let at =
                |spoke: usize, score: f64| shape::polar(angle(spoke), radius.at(score)) + center;
            let spokes = 0..TRAITS.len();
            let grid = frame.theme().grid;

            for tick in radius.ticks(5).into_iter().skip(1) {
                let ring = spokes.clone().map(|spoke| at(spoke, tick.value));
                frame.stroke(shape::line(ring, Curve::LinearClosed), grid);
            }
            for (spoke, name) in TRAITS.into_iter().enumerate() {
                frame.stroke(Line::new(center.to_point(), at(spoke, 10.0)), grid);
                let tip = shape::polar(angle(spoke), outer + 10.0);
                let label = Label::new(name).at(tip + center);
                frame.draw(if tip.x.abs() < 1.0 && tip.y < 0.0 {
                    label.above()
                } else if tip.x.abs() < 1.0 {
                    label.below()
                } else if tip.x > 0.0 {
                    label.right_of()
                } else {
                    label.left_of()
                });
            }

            let shoes = shoe_scores();
            for (shoe, color) in shoes.iter().zip(frame.theme().palette.clone()) {
                let corners = spokes.clone().map(|spoke| at(spoke, shoe.scores[spoke]));
                let outline = shape::line(corners.clone(), Curve::LinearClosed);
                frame.fill(&outline, color.opacity(0.15));
                frame.stroke(outline, Stroke::new(color).width(2.0));
                for corner in corners {
                    frame.fill(Circle::new(corner, 3.0), color);
                }
            }
            for tick in radius.ticks(5).into_iter().skip(1) {
                let label = Label::new(tick.label).size(10.0);
                frame.draw(label.at(at(0, tick.value) + (6.0, 0.0)));
            }
        });
        div()
            .relative()
            .size_full()
            .child(radar)
            .child(div().absolute().top_4().left_4().child(legend))
    }
}
