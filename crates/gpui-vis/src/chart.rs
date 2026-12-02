//! The chart element.

use std::{
    cell::{Cell, RefCell},
    panic::Location,
    rc::Rc,
};

use gpui::{
    Anchor, AnyElement, App, AvailableSpace, Bounds, CursorStyle, Element, ElementId,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, IntoElement as _, LayoutId,
    MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    PinchEvent, Pixels, Refineable as _, ScrollEvent, Style, StyleRefinement, Styled, Window,
    anchored, deferred, div, point, px, relative, size,
};
use kurbo::{Point, Size};

use crate::{
    Drag, Frame, Theme,
    frame::{KeptValues, Outlines, Recording, Tooltip},
    gesture::{Listener, Listeners, Wheel},
    raster::Discarded,
    zoom::Transform,
};

/// The distance between a tooltip and its point, along each axis.
const TOOLTIP_GAP: f32 = 8.0;
/// How far the pointer may travel between press and release for the pair to count as a click.
const CLICK_TRAVEL: f64 = 4.0;
/// The zoom per pixel of scrolling, as a power of two. It is d3-zoom's default.
const WHEEL_ZOOM: f64 = 0.002;
/// The pixels that one line of an imprecise wheel stands for.
const WHEEL_LINE: f32 = 20.0;
/// The least distance between a tooltip and the window's edge.
const TOOLTIP_WINDOW_MARGIN: f32 = 4.0;

/// Creates a chart that draws with `draw`.
///
/// The closure runs once per frame, after layout, so the [`Frame`] it receives
/// knows its size. The chart fills its parent unless sized with GPUI's style
/// methods such as `w` and `h`.
///
/// Charts built in a loop share one call site. Give each its own [`Chart::id`].
///
/// A chart that reads [`Frame::pointer`] redraws its view on every pointer
/// move. Put a chart with much data in a view of its own, so that the move
/// redraws nothing else, and keep what is costly with [`Frame::kept`].
///
/// # Examples
///
/// ```
/// use gpui::Styled;
/// use gpui_vis::{Circle, chart};
///
/// let element = chart(|frame| {
///     let dot = Circle::new(frame.center(), 20.0);
///     frame.fill(dot, gpui::blue());
/// })
/// .h(gpui::px(240.0));
/// ```
#[track_caller]
pub fn chart(draw: impl FnOnce(&mut Frame<'_>) + 'static) -> Chart {
    let source = Location::caller();
    Chart {
        draw: Some(Box::new(draw)),
        id: ElementId::CodeLocation(*source),
        source,
        style: StyleRefinement::default(),
        theme: None,
    }
}

/// A GPUI element that draws a chart. Create it with [`chart`].
///
/// # Examples
///
/// ```
/// use gpui::Styled;
/// use gpui_vis::{Chart, Theme, chart};
///
/// let element: Chart = chart(|_| {}).theme(Theme::dark()).size_full();
/// ```
pub struct Chart {
    draw: Option<Box<DrawChart>>,
    id: ElementId,
    source: &'static Location<'static>,
    style: StyleRefinement,
    theme: Option<Theme>,
}

type DrawChart = dyn FnOnce(&mut Frame<'_>);

impl Chart {
    /// Sets the identity that keeps the chart's pointer state between frames.
    ///
    /// The default is the call site of [`chart`].
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Chart, chart};
    ///
    /// let rows: Vec<Chart> = (0..3_usize).map(|row| chart(|_| {}).id(row)).collect();
    /// ```
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the theme. By default the chart follows the window's light or dark appearance.
    ///
    /// # Examples
    ///
    /// ```
    /// use gpui_vis::{Theme, chart};
    ///
    /// let theme = Theme { font_size: 14.0, ..Theme::light() };
    /// let element = chart(|_| {}).theme(theme);
    /// ```
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl Styled for Chart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a chart keeps from one frame to the next.
#[derive(Clone, Default)]
struct Kept {
    pointer: Pointer,
    outlines: Rc<RefCell<Outlines>>,
    values: KeptValues,
}

/// Pointer state that outlives one frame.
#[derive(Clone, Default)]
struct Pointer {
    hovered: Rc<Cell<bool>>,
    /// Set when the pointer leaves the window, because GPUI keeps the last position.
    exited: Rc<Cell<bool>>,
    press: Rc<RefCell<Option<Press>>>,
}

/// A left button that is down, and the drag listeners that were under it when it went down.
#[derive(Clone)]
struct Press {
    /// In the chart's coordinates.
    start: Point,
    modifiers: gpui::Modifiers,
    drags: Vec<Listener<Drag>>,
}

impl Press {
    fn report(&self, current: Point, ended: bool, window: &mut Window, cx: &mut App) {
        for drag in &self.drags {
            let drag_in_frame = Drag {
                start: self.start - drag.offset,
                current: current - drag.offset,
                ended,
                pressed_with: self.modifiers,
            };
            (drag.handler)(&drag_in_frame, window, cx);
        }
    }
}

/// What prepaint hands to paint.
pub struct Prepainted {
    recording: Recording,
    hitbox: Hitbox,
    kept: Kept,
    tooltips: Vec<AnyElement>,
    cursors: Vec<(Hitbox, CursorStyle)>,
}

impl Element for Chart {
    type RequestLayoutState = Style;
    type PrepaintState = Option<Prepainted>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        Some(self.source)
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Style) {
        let mut style = Style::default();
        style.refine(&self.style);
        if self.style.size.width.is_none() {
            style.size.width = relative(1.).into();
        }
        if self.style.size.height.is_none() {
            style.size.height = relative(1.).into();
        }
        (window.request_layout(style.clone(), [], cx), style)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        style: &mut Style,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Prepainted> {
        let kept = window.with_element_state(id?, |kept: Option<Kept>, _| {
            let kept = kept.unwrap_or_default();
            (kept.clone(), kept)
        });
        let pointer = &kept.pointer;
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let position = (pointer.hovered.get() && !pointer.exited.get())
            .then(|| window.mouse_position())
            .filter(|position| bounds.contains(position))
            .map(|position| local(position, bounds));
        let theme = self
            .theme
            .take()
            .unwrap_or_else(|| Theme::matching(window.appearance()));
        let mut recording = Recording::new(theme, position, kept.values.clone());
        let size = Size::new(bounds.size.width.into(), bounds.size.height.into());
        let draw = self.draw.take()?;
        let mut tooltips = Vec::new();
        if size.width > 0.0 && size.height > 0.0 {
            window.with_text_style(style.text_style().cloned(), |window| {
                draw(&mut Frame::new(window, cx, &mut recording, size));
                for tooltip in recording.tooltips() {
                    let mut overlay = floating(tooltip, recording.theme(), bounds.origin);
                    overlay.prepaint_as_root(bounds.origin, AvailableSpace::min_size(), window, cx);
                    tooltips.push(overlay);
                }
            });
        }
        let cursors = recording.cursors().into_iter().map(|(area, style)| {
            let origin = bounds.origin + point(px(area.x0 as f32), px(area.y0 as f32));
            let extent = gpui::size(px(area.width() as f32), px(area.height() as f32));
            let over = Bounds::new(origin, extent);
            (window.insert_hitbox(over, HitboxBehavior::Normal), style)
        });
        Some(Prepainted {
            cursors: cursors.collect(),
            recording,
            hitbox,
            kept,
            tooltips,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        style: &mut Style,
        prepainted: &mut Option<Prepainted>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(prepainted) = prepainted else { return };
        for image in Discarded::take(cx) {
            cx.drop_image(image, Some(window));
        }
        let recording = &mut prepainted.recording;
        let pointer = &prepainted.kept.pointer;
        let outlines = &mut prepainted.kept.outlines.borrow_mut();
        style.paint(bounds, window, cx, |window, cx| {
            recording.replay(bounds.origin, outlines, window, cx);
        });
        for tooltip in &mut prepainted.tooltips {
            tooltip.paint(window, cx);
        }
        track_hover(
            pointer,
            &prepainted.hitbox,
            recording.reads_pointer(),
            window,
        );
        for (hitbox, style) in &prepainted.cursors {
            window.set_cursor_style(*style, hitbox);
        }
        let Listeners {
            clicks,
            drags,
            wheels,
        } = recording.listeners();
        track_presses(pointer, &prepainted.hitbox, clicks, drags, window);
        if !wheels.is_empty() {
            track_wheel(&prepainted.hitbox, wheels.into(), window);
        }
    }
}

/// Wraps a tooltip's content in a box that is drawn after the rest of the window.
///
/// The box is attached to a square around the point, which keeps the gap when
/// GPUI moves the box to another side of the point at a window edge.
fn floating(tooltip: Tooltip, theme: &Theme, origin: gpui::Point<Pixels>) -> AnyElement {
    let at = origin + point(px(tooltip.at.x as f32), px(tooltip.at.y as f32));
    let gap = point(px(TOOLTIP_GAP), px(TOOLTIP_GAP));
    let around = Bounds::new(at - gap, size(gap.x * 2.0, gap.y * 2.0));
    let content = div()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .text_color(theme.text)
        .text_size(px(theme.font_size as f32))
        .shadow_md()
        .child(tooltip.content);
    let placed = anchored()
        .attach(around, Anchor::TopRight)
        .anchor(Anchor::BottomLeft)
        .snap_to_window_with_margin(px(TOOLTIP_WINDOW_MARGIN))
        .child(content);
    deferred(placed).with_priority(1).into_any_element()
}

fn local(position: gpui::Point<Pixels>, bounds: Bounds<Pixels>) -> Point {
    Point::new(
        f64::from(position.x - bounds.origin.x),
        f64::from(position.y - bounds.origin.y),
    )
}

/// Keeps the hover state current and redraws the view when a chart that reads the pointer needs it.
///
/// A hitbox inserted this frame cannot report hover during this frame's
/// prepaint. Hover is therefore stored here, during paint and from listeners,
/// and read on the next prepaint.
fn track_hover(pointer: &Pointer, hitbox: &Hitbox, reads_pointer: bool, window: &mut Window) {
    let hovered = !pointer.exited.get() && hitbox.is_hovered(window);
    if pointer.hovered.replace(hovered) != hovered && reads_pointer {
        window.request_animation_frame();
    }
    let view = window.current_view();
    window.on_mouse_event({
        let (pointer, hitbox) = (pointer.clone(), hitbox.clone());
        move |_: &MouseMoveEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            pointer.exited.set(false);
            let hovered = hitbox.is_hovered(window);
            let was_hovered = pointer.hovered.replace(hovered);
            if reads_pointer && (hovered || was_hovered) {
                cx.notify(view);
            }
        }
    });
    window.on_mouse_event({
        let pointer = pointer.clone();
        move |_: &MouseExitEvent, phase, _, cx| {
            if !phase.bubble() {
                return;
            }
            pointer.exited.set(true);
            if pointer.hovered.replace(false) && reads_pointer {
                cx.notify(view);
            }
        }
    });
}

/// Follows the left button from press to release, and reports drags and clicks.
///
/// The drag listeners under a press are kept with it. They take the whole
/// drag, though each frame registers new ones.
fn track_presses(
    pointer: &Pointer,
    hitbox: &Hitbox,
    clicks: Vec<Listener<Point>>,
    drags: Vec<Listener<Drag>>,
    window: &mut Window,
) {
    if clicks.is_empty() && drags.is_empty() && pointer.press.borrow().is_none() {
        return;
    }
    window.on_mouse_event({
        let (pointer, hitbox) = (pointer.clone(), hitbox.clone());
        move |event: &MouseDownEvent, phase, window, _| {
            if phase.bubble() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                let start = local(event.position, hitbox.bounds);
                let under = |drag: &&Listener<Drag>| drag.area.contains(start);
                let drags = drags.iter().filter(under).cloned().collect();
                let modifiers = event.modifiers;
                pointer.press.replace(Some(Press {
                    start,
                    modifiers,
                    drags,
                }));
            }
        }
    });
    window.on_mouse_event({
        let (pointer, hitbox) = (pointer.clone(), hitbox.clone());
        move |event: &MouseMoveEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            let Some(press) = pointer.press.borrow().clone() else {
                return;
            };
            // The release was missed, for example outside the window.
            let ended = !event.dragging();
            if ended {
                pointer.press.take();
            }
            press.report(local(event.position, hitbox.bounds), ended, window, cx);
        }
    });
    window.on_mouse_event({
        let (pointer, hitbox) = (pointer.clone(), hitbox.clone());
        move |event: &MouseUpEvent, phase, window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left {
                return;
            }
            let Some(press) = pointer.press.take() else {
                return;
            };
            let position = local(event.position, hitbox.bounds);
            press.report(position, true, window, cx);
            if (position - press.start).hypot() > CLICK_TRAVEL || !hitbox.is_hovered(window) {
                return;
            }
            for click in clicks.iter().filter(|click| click.area.contains(position)) {
                (click.handler)(&(position - click.offset), window, cx);
            }
        }
    });
}

/// Reports scrolling and pinching over the chart as zoom steps, and keeps them from a scrolling parent.
fn track_wheel(hitbox: &Hitbox, wheels: Rc<[Listener<Wheel>]>, window: &mut Window) {
    // What each listener has been told since this frame, so that a step adds to the ones before it.
    let zoomed = Rc::new(RefCell::new(vec![Transform::IDENTITY; wheels.len()]));
    let view = window.current_view();
    let report = move |wheels: &[Listener<Wheel>],
                       hitbox: &Hitbox,
                       position: gpui::Point<Pixels>,
                       factor: f64,
                       pan: f64,
                       window: &mut Window,
                       cx: &mut App| {
        let at = local(position, hitbox.bounds);
        let mut zoomed = zoomed.borrow_mut();
        let listening = wheels.iter().zip(zoomed.iter_mut());
        for (wheel, zoomed) in listening.filter(|(wheel, _)| wheel.area.contains(at)) {
            *zoomed = zoomed.scaled_about(at - wheel.offset, factor);
            zoomed.x += pan;
            (wheel.handler)(&Wheel { zoomed: *zoomed }, window, cx);
            cx.stop_propagation();
            // A listener may turn a step down and draw nothing. The steps must still start over.
            cx.notify(view);
        }
    };
    window.on_mouse_event({
        let (hitbox, wheels, report) = (hitbox.clone(), wheels.clone(), report.clone());
        move |event: &ScrollEvent, phase, window, cx| {
            if phase.bubble() && hitbox.should_handle_scroll(window) {
                let delta = event.delta.pixel_delta(px(WHEEL_LINE));
                let factor = (f64::from(delta.y) * WHEEL_ZOOM).exp2();
                let pan = f64::from(delta.x);
                report(&wheels, &hitbox, event.position, factor, pan, window, cx);
            }
        }
    });
    window.on_mouse_event({
        let hitbox = hitbox.clone();
        move |event: &PinchEvent, phase, window, cx| {
            let factor = 1.0 + f64::from(event.delta);
            if phase.bubble() && hitbox.is_hovered(window) && factor > 0.0 {
                report(&wheels, &hitbox, event.position, factor, 0.0, window, cx);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use gpui::{Context, IntoElement, Render, TestAppContext};

    use super::*;
    use crate::Raster;

    /// A chart that draws a raster for as long as the view holds one.
    struct Rastered {
        raster: Rc<RefCell<Option<Raster>>>,
        makes_one: bool,
    }

    impl Render for Rastered {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (kept, makes_one) = (self.raster.clone(), self.makes_one);
            chart(move |frame| {
                if makes_one {
                    let raster = frame.rasterized_dots([(20.0, 20.0)], 4.0, gpui::red());
                    frame.draw(&raster);
                    kept.replace(Some(raster));
                } else {
                    kept.take();
                }
            })
        }
    }

    /// A chart that counts how often it makes the value it keeps for `key`.
    struct Keeping {
        key: u32,
        made: Rc<Cell<u32>>,
    }

    impl Render for Keeping {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (key, made) = (self.key, self.made.clone());
            chart(move |frame| {
                let value = frame.kept(key, |_| {
                    made.set(made.get() + 1);
                    key * 2
                });
                assert_eq!(value, key * 2);
            })
        }
    }

    #[gpui::test]
    fn a_kept_value_is_made_again_only_when_its_key_changes(cx: &mut TestAppContext) {
        let made = Rc::new(Cell::new(0));
        let (view, cx) = cx.add_window_view({
            let made = made.clone();
            move |_, _| Keeping { key: 1, made }
        });
        assert_eq!(made.get(), 1);

        view.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(made.get(), 1);

        view.update(cx, |view, cx| {
            view.key = 2;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(made.get(), 2);
    }

    #[gpui::test]
    fn a_dropped_raster_leaves_the_atlas_when_a_chart_next_paints(cx: &mut TestAppContext) {
        let raster = Rc::new(RefCell::new(None));
        let (view, cx) = cx.add_window_view({
            let raster = raster.clone();
            move |_, _| Rastered {
                raster,
                makes_one: true,
            }
        });
        let image = raster.borrow().as_ref().expect("a raster").image();
        assert!(cx.update(|window, _| window.has_image_atlas_entry(&image)));

        view.update(cx, |view, cx| {
            view.makes_one = false;
            cx.notify();
        });
        cx.run_until_parked();
        assert!(raster.borrow().is_none());
        assert!(!cx.update(|window, _| window.has_image_atlas_entry(&image)));
    }
}
