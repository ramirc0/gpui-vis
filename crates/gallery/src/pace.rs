//! The redraw readout of the windowed gallery.
//!
//! [`timed`] wraps a page and measures each of its redraws. [`readout`] shows what they cost.

use std::{
    cell::RefCell,
    collections::VecDeque,
    env, mem,
    rc::Rc,
    sync::LazyLock,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, Canvas, DispatchPhase, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, MouseMoveEvent, Pixels, ScrollEvent, SharedString,
    Style, TextAlign, TextRun, Window, canvas, point, px, relative,
};

/// The redraws of a page in the current run of frames.
///
/// A run is a series of frames less than [`Pace::PAUSE`] apart, such as the
/// ones a moving pointer causes. GPUI draws only on change, so an idle page
/// has a run of one frame and no frame rate.
#[derive(Debug, Default)]
pub struct Pace {
    /// What the frame under way has cost so far.
    spent: Duration,
    /// When each frame of the run ended and what it cost.
    frames: VecDeque<(Instant, Duration)>,
    /// The page being timed, for the log.
    page: &'static str,
    /// What the user last did with the pointer, for the log: `hover`, `drag` or `wheel`.
    action: &'static str,
}

impl Pace {
    /// The gap between two frames that ends a run.
    pub const PAUSE: Duration = Duration::from_millis(250);
    /// How far back the readout looks within a run.
    pub const WINDOW: Duration = Duration::from_secs(1);

    /// Returns an empty record for the page named `page`.
    pub fn of(page: &'static str) -> Self {
        Self {
            page,
            action: "idle",
            ..Self::default()
        }
    }

    /// Adds `time` to the cost of the frame under way.
    pub fn spend(&mut self, time: Duration) {
        self.spent += time;
    }

    /// Ends the frame under way at `at`.
    pub fn frame_drawn(&mut self, at: Instant) {
        let paused = |(last, _): &(Instant, Duration)| at.duration_since(*last) > Self::PAUSE;
        if self.frames.back().is_some_and(paused) {
            self.frames.clear();
        }
        self.frames.push_back((at, mem::take(&mut self.spent)));
        let old = |(first, _): &(Instant, Duration)| at.duration_since(*first) > Self::WINDOW;
        while self.frames.front().is_some_and(old) {
            self.frames.pop_front();
        }
    }

    /// Returns the cost of the last frame and its distance from the one before,
    /// such as `1.420 ms, 16.7 ms after the last`. The first frame of a run has no distance.
    pub fn latest(&self) -> String {
        let mut latest = self.frames.iter().rev();
        let Some((at, cost)) = latest.next() else {
            return String::new();
        };
        let cost = cost.as_secs_f64() * 1000.0;
        match latest.next() {
            Some((before, _)) => {
                let gap = at.duration_since(*before).as_secs_f64() * 1000.0;
                format!("{cost:.3} ms, {gap:.1} ms after the last")
            }
            None => format!("{cost:.3} ms"),
        }
    }

    /// Returns the mean cost of a frame in the run, such as `1.42 ms`.
    ///
    /// A run of two or more frames adds its rate, as in `1.42 ms  60 fps`.
    /// The text is empty before the first frame.
    pub fn readout(&self) -> String {
        let (Some((first, _)), Some((last, _))) = (self.frames.front(), self.frames.back()) else {
            return String::new();
        };
        let count = self.frames.len();
        let total: Duration = self.frames.iter().map(|(_, cost)| *cost).sum();
        let cost = total.as_secs_f64() * 1000.0 / count as f64;
        let span = last.duration_since(*first).as_secs_f64();
        if span > 0.0 {
            let rate = (count - 1) as f64 / span;
            format!("{cost:.2} ms  {rate:.0} fps")
        } else {
            format!("{cost:.2} ms")
        }
    }
}

/// Returns whether the gallery was started with `GALLERY_LOG` set.
///
/// The gallery then prints each page it opens and each redraw to standard error,
/// so the numbers of the readout can be read from a file.
pub fn logs() -> bool {
    static LOGS: LazyLock<bool> = LazyLock::new(|| env::var_os("GALLERY_LOG").is_some());
    *LOGS
}

/// Wraps `page` so that each of its redraws is recorded in `pace`.
///
/// A redraw is the page's render, layout, prepaint and paint. It leaves out
/// what the GPU does with the frame afterward. With [`logs`], each redraw is also printed.
pub fn timed(page: impl IntoElement, pace: Rc<RefCell<Pace>>) -> impl IntoElement {
    Timed {
        page: page.into_any_element(),
        pace,
    }
}

/// Returns an element that writes `pace` as text, right-aligned in its bounds.
///
/// Place it after the [`timed`] page, so that it paints once the page's frame has ended.
pub fn readout(pace: Rc<RefCell<Pace>>) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let text = SharedString::from(pace.borrow().readout());
            let style = window.text_style();
            let run = TextRun {
                len: text.len(),
                font: style.font(),
                color: style.color.opacity(0.6),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window.text_system().shape_line(text, px(11.), &[run], None);
            let origin = point(bounds.right() - line.width(), bounds.top());
            line.paint(
                origin,
                bounds.size.height,
                TextAlign::Left,
                None,
                window,
                cx,
            )
            .ok();
        },
    )
}

struct Timed {
    page: AnyElement,
    pace: Rc<RefCell<Pace>>,
}

impl Timed {
    fn time<T>(&mut self, step: impl FnOnce(&mut AnyElement) -> T) -> T {
        let started = Instant::now();
        let result = step(&mut self.page);
        self.pace.borrow_mut().spend(started.elapsed());
        result
    }
}

impl Element for Timed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let page = self.time(|page| page.request_layout(window, cx));
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [page], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.time(|page| page.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.time(|page| page.paint(window, cx));
        let mut pace = self.pace.borrow_mut();
        pace.frame_drawn(Instant::now());
        if logs() {
            eprintln!("redraw {} {} {}", pace.page, pace.action, pace.latest());
            let moved = self.pace.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    let dragging = event.pressed_button.is_some();
                    moved.borrow_mut().action = if dragging { "drag" } else { "hover" };
                }
            });
            let scrolled = self.pace.clone();
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    scrolled.borrow_mut().action = "wheel";
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pace(frames: &[(u64, u64)]) -> Pace {
        let start = Instant::now();
        let mut pace = Pace::default();
        for &(at, cost) in frames {
            pace.spend(Duration::from_millis(cost));
            pace.frame_drawn(start + Duration::from_millis(at));
        }
        pace
    }

    #[test]
    fn nothing_is_shown_before_the_first_frame() {
        assert_eq!(Pace::default().readout(), "");
    }

    #[test]
    fn one_frame_has_a_cost_and_no_rate() {
        assert_eq!(pace(&[(0, 3)]).readout(), "3.00 ms");
    }

    #[test]
    fn the_parts_of_a_frame_add_up() {
        let mut pace = Pace::default();
        pace.spend(Duration::from_micros(250));
        pace.spend(Duration::from_micros(1250));
        pace.frame_drawn(Instant::now());
        assert_eq!(pace.readout(), "1.50 ms");
    }

    #[test]
    fn a_run_shows_its_mean_cost_and_its_rate() {
        let run = pace(&[(0, 2), (20, 4), (40, 6)]);
        assert_eq!(run.readout(), "4.00 ms  50 fps");
    }

    #[test]
    fn the_latest_frame_has_its_cost_and_its_distance_from_the_one_before() {
        assert_eq!(Pace::default().latest(), "");
        assert_eq!(pace(&[(0, 3)]).latest(), "3.000 ms");
        assert_eq!(
            pace(&[(0, 3), (20, 5)]).latest(),
            "5.000 ms, 20.0 ms after the last"
        );
    }

    #[test]
    fn a_pause_starts_a_new_run() {
        let run = pace(&[(0, 2), (20, 4), (271, 8)]);
        assert_eq!(run.readout(), "8.00 ms");
    }

    #[test]
    fn frames_older_than_the_window_are_dropped() {
        let run = pace(&[
            (0, 9),
            (200, 1),
            (400, 1),
            (600, 1),
            (800, 1),
            (1000, 1),
            (1200, 1),
        ]);
        assert_eq!(run.readout(), "1.00 ms  5 fps");
    }

    #[cfg(feature = "screenshot")]
    mod drawn {
        use gpui::{
            Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, red,
        };

        use super::super::*;

        struct Host {
            pace: Rc<RefCell<Pace>>,
        }

        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .child(timed(div().size_full().bg(red()), self.pace.clone()))
                    .child(readout(self.pace.clone()).absolute().top_0().right_0())
            }
        }

        #[gpui::test]
        fn a_timed_page_is_drawn_at_full_size_and_its_frame_is_recorded(cx: &mut TestAppContext) {
            let pace = Rc::new(RefCell::new(Pace::default()));
            let (_, cx) = cx.add_window_view({
                let pace = pace.clone();
                move |_, _| Host { pace }
            });
            let (page, expected) = cx.update(|window, _| {
                let page = window
                    .painted_quads()
                    .into_iter()
                    .find(|quad| quad.background == red().into())
                    .expect("the page is painted");
                (page, window.viewport_size().scale(window.scale_factor()))
            });
            assert_eq!(page.bounds.size, expected);
            assert!(pace.borrow().readout().ends_with(" ms"));
        }
    }
}
