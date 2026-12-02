//! What the benchmark pages share to stay smooth while a zoom or a pan lasts.
//!
//! A page with a million marks draws them as one image. Making that image
//! takes longer than a frame, so the page stretches the last image for as
//! long as the view keeps moving and makes a sharp one once it rests.

use std::time::Duration;

use gpui::{Context, Task};
use gpui_vis::{Rect, zoom::Transform};

/// How long the view must hold still before a page makes a sharp image.
const REST: Duration = Duration::from_millis(120);

/// Calls `then` on the view once [`REST`] has passed, and draws the view again.
///
/// Dropping the task calls it off, so a page that keeps the latest task in a
/// field hears of a rest only after the last move.
pub fn after_rest<V: 'static>(
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V) + 'static,
) -> Task<()> {
    cx.spawn(async move |view, cx| {
        cx.background_executor().timer(REST).await;
        view.update(cx, |view, cx| {
            then(view);
            cx.notify();
        })
        .ok();
    })
}

/// Returns where an image that filled a plot of `size` under the zoom `made` lies under the zoom `now`.
pub fn carried(made: Transform, now: Transform, size: (f64, f64)) -> Rect {
    let moved = |corner: (f64, f64)| now.apply(made.invert(corner));
    Rect::from_points(moved((0.0, 0.0)), moved(size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_stays_put_under_its_own_zoom() {
        let zoom = Transform {
            scale: 3.0,
            x: -40.0,
            y: 25.0,
        };
        let same = carried(zoom, zoom, (800.0, 400.0));
        let corners = [same.x0, same.y0, same.x1, same.y1];
        let expected = [0.0, 0.0, 800.0, 400.0];
        assert!(
            corners
                .iter()
                .zip(expected)
                .all(|(corner, expected)| (corner - expected).abs() < 1e-9)
        );
    }

    #[test]
    fn an_image_grows_and_shifts_with_the_zoom_that_follows() {
        let made = Transform::IDENTITY;
        let now = Transform {
            scale: 2.0,
            x: -100.0,
            y: 10.0,
        };
        assert_eq!(
            carried(made, now, (800.0, 400.0)),
            Rect::new(-100.0, 10.0, 1500.0, 810.0)
        );
    }
}
