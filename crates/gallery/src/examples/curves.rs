//! Every curve over the same points. Closed curves are filled.

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Circle, Curve, Label, Margin, Stroke, chart, scale, shape};

const POINTS: [(f64, f64); 7] = [
    (0.0, 0.25),
    (1.0, 0.8),
    (2.0, 0.45),
    (3.0, 0.5),
    (4.0, 0.1),
    (5.0, 0.9),
    (6.0, 0.6),
];

const CURVES: [(&str, Curve); 20] = [
    ("Linear", Curve::Linear),
    ("LinearClosed", Curve::LinearClosed),
    ("Step", Curve::Step),
    ("StepBefore", Curve::StepBefore),
    ("StepAfter", Curve::StepAfter),
    ("Basis", Curve::Basis),
    ("BasisClosed", Curve::BasisClosed),
    ("BasisOpen", Curve::BasisOpen),
    ("Bundle, beta 0.5", Curve::Bundle { beta: 0.5 }),
    ("Natural", Curve::Natural),
    ("Cardinal, tension 0", Curve::Cardinal { tension: 0.0 }),
    ("CardinalClosed", Curve::CardinalClosed { tension: 0.0 }),
    ("CardinalOpen", Curve::CardinalOpen { tension: 0.0 }),
    ("MonotoneX", Curve::MonotoneX),
    ("MonotoneY", Curve::MonotoneY),
    ("CatmullRom, alpha 0.5", Curve::CatmullRom { alpha: 0.5 }),
    ("CatmullRomClosed", Curve::CatmullRomClosed { alpha: 0.5 }),
    ("CatmullRomOpen", Curve::CatmullRomOpen { alpha: 0.5 }),
    ("BumpX", Curve::BumpX),
    ("BumpY", Curve::BumpY),
];

const COLUMNS: usize = 5;
const ROWS: usize = 4;

struct CurvesExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| CurvesExample).into()
}

impl Render for CurvesExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let (width, height) = (frame.width(), frame.height());
            let (cell_width, cell_height) = (width / COLUMNS as f64, height / ROWS as f64);
            let (blue, gray) = (frame.theme().palette[0], frame.theme().axis);
            for (index, (name, curve)) in CURVES.into_iter().enumerate() {
                let (column, row) = ((index % COLUMNS) as f64, (index / COLUMNS) as f64);
                let mut cell = frame.inset(Margin {
                    top: row * cell_height + 34.0,
                    right: width - (column + 1.0) * cell_width + 16.0,
                    bottom: height - (row + 1.0) * cell_height + 12.0,
                    left: column * cell_width + 16.0,
                });
                let x = scale::Linear::new(POINTS.map(|point| point.0), cell.x_range());
                let y = scale::Linear::new([0.0, 1.0], cell.y_range());
                let points = POINTS.map(|point| (x.at(point.0), y.at(point.1)));
                let path = shape::line(points, curve);

                if name.contains("Closed") {
                    cell.fill(&path, blue.opacity(0.15));
                }
                cell.stroke(path, Stroke::new(blue).width(1.5));
                for point in points {
                    cell.fill(Circle::new(point, 2.0), gray);
                }
                cell.draw(Label::new(name).at((0.0, -14.0)));
            }
        })
    }
}
