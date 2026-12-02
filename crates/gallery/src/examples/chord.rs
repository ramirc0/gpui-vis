//! A chord diagram of commutes between districts. The district under the pointer keeps its ribbons bright.

use std::f64::consts::TAU;

use gpui::{AnyView, App, AppContext, Context, IntoElement, Render, Window};
use gpui_vis::{Label, chart, chord::Chord, shape::polar};

use crate::data::{COMMUTES, DISTRICTS};

/// The width of the ring of districts.
const THICKNESS: f64 = 14.0;

struct ChordExample;

/// Opens the page.
pub fn open(cx: &mut App) -> AnyView {
    cx.new(|_| ChordExample).into()
}

impl Render for ChordExample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        chart(|frame| {
            let radius = (frame.width().min(frame.height()) / 2.0 - 36.0).max(2.0 * THICKNESS);
            let mut circle = frame.translated(frame.center());
            let (palette, text) = (circle.theme().palette.clone(), circle.theme().text);
            let chords = Chord::new()
                .pad_angle(0.04)
                .sort_subgroups(|a, b| b.total_cmp(a))
                .chords(&COMMUTES);
            let hovered = circle.pointer().and_then(|pointer| {
                let angle = pointer.x.atan2(-pointer.y).rem_euclid(TAU);
                let distance = pointer.to_vec2().hypot();
                let on_ring = distance >= radius - THICKNESS && distance <= radius + 20.0;
                let group = chords
                    .groups
                    .iter()
                    .find(|group| on_ring && group.start_angle <= angle && angle < group.end_angle);
                group.map(|group| group.index)
            });

            for ribbon in &chords.ribbons {
                let is_lit = hovered.is_none_or(|district| {
                    ribbon.source.index == district || ribbon.target.index == district
                });
                let color = palette[ribbon.source.index % palette.len()];
                let outline = ribbon.padded(0.01).path(radius - THICKNESS - 3.0);
                circle.fill(outline, color.opacity(if is_lit { 0.7 } else { 0.08 }));
            }
            for group in &chords.groups {
                let arc = group.sector(radius - THICKNESS, radius);
                circle.fill(arc.path(), palette[group.index % palette.len()]);
                let middle = f64::midpoint(group.start_angle, group.end_angle);
                let name = Label::new(DISTRICTS[group.index]).color(text);
                let name = name.at(polar(middle, radius + 8.0));
                circle.draw(if middle < TAU / 2.0 {
                    name
                } else {
                    name.left_of()
                });
            }
            if let Some(district) = hovered {
                let group = chords.groups[district];
                let tip = format!(
                    "{}  {:.1}k commutes from here",
                    DISTRICTS[district], group.value
                );
                let middle = f64::midpoint(group.start_angle, group.end_angle);
                circle.tooltip(polar(middle, radius), tip);
            }
        })
    }
}
