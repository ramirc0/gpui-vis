//! After d3-hierarchy's `pack/siblings.js`.

use kurbo::{Circle, Point};

use super::enclose::enclose_shuffled;
use crate::lcg::Lcg;

/// Packs circles of the given radii around the origin so that they touch
/// without overlap. The circles come back in the order of the radii.
///
/// The first circles land in the middle, so sort the radii in descending
/// order for a tight packing.
///
/// # Panics
///
/// Panics if rounding error keeps the packing from finding the circle
/// around the result. d3 throws there.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::pack_siblings;
/// use gpui_vis_layout::kurbo::Circle;
///
/// let circles = pack_siblings([2.0, 1.0]);
/// assert_eq!(circles, [Circle::new((-1.0, 0.0), 2.0), Circle::new((2.0, 0.0), 1.0)]);
/// ```
pub fn pack_siblings(radii: impl IntoIterator<Item = f64>) -> Vec<Circle> {
    let circle = |radius| Circle::new(Point::ZERO, radius);
    let mut circles: Vec<Circle> = radii.into_iter().map(circle).collect();
    pack(&mut circles, &mut Lcg::new(1));
    circles
}

/// Places `circles` about the origin and returns the radius of the circle around them.
pub(super) fn pack(circles: &mut [Circle], random: &mut Lcg) -> f64 {
    let count = circles.len();
    if count == 0 {
        return 0.0;
    }
    circles[0].center = Point::ZERO;
    if count == 1 {
        return circles[0].radius;
    }
    circles[0].center.x = -circles[1].radius;
    circles[1].center = Point::new(circles[0].radius, 0.0);
    if count == 2 {
        return circles[0].radius + circles[1].radius;
    }
    circles[2].center = place(circles[1], circles[0], circles[2].radius);

    // The front chain is a ring of circles around the packed ones.
    let mut next = vec![0; count];
    let mut previous = vec![0; count];
    let (mut a, mut b) = (0, 1);
    (next[0], next[1], next[2]) = (1, 2, 0);
    (previous[0], previous[1], previous[2]) = (2, 0, 1);

    let mut c = 3;
    'pack: while c < count {
        circles[c].center = place(circles[a], circles[b], circles[c].radius);

        // Find the nearest circle on the chain that the new one overlaps,
        // going both ways along the chain. Cut the chain there and retry.
        let (mut ahead, mut behind) = (next[b], previous[a]);
        let (mut reach_ahead, mut reach_behind) = (circles[b].radius, circles[a].radius);
        loop {
            if reach_ahead <= reach_behind {
                if intersects(circles[ahead], circles[c]) {
                    b = ahead;
                    next[a] = b;
                    previous[b] = a;
                    continue 'pack;
                }
                reach_ahead += circles[ahead].radius;
                ahead = next[ahead];
            } else {
                if intersects(circles[behind], circles[c]) {
                    a = behind;
                    next[a] = b;
                    previous[b] = a;
                    continue 'pack;
                }
                reach_behind += circles[behind].radius;
                behind = previous[behind];
            }
            if ahead == next[behind] {
                break;
            }
        }

        previous[c] = a;
        next[c] = b;
        next[a] = c;
        previous[b] = c;
        b = c;

        // The next circle goes beside the pair nearest the middle.
        let score = |node: usize| {
            let (one, other) = (circles[node], circles[next[node]]);
            let sum = one.radius + other.radius;
            let x = (one.center.x * other.radius + other.center.x * one.radius) / sum;
            let y = (one.center.y * other.radius + other.center.y * one.radius) / sum;
            x * x + y * y
        };
        let mut least = score(a);
        let mut node = next[c];
        while node != b {
            let candidate = score(node);
            if candidate < least {
                a = node;
                least = candidate;
            }
            node = next[node];
        }
        b = next[a];
        c += 1;
    }

    let mut chain = vec![circles[b]];
    let mut node = next[b];
    while node != b {
        chain.push(circles[node]);
        node = next[node];
    }
    let around = enclose_shuffled(chain, random).expect("the chain holds three circles or more");
    for circle in circles {
        circle.center -= around.center.to_vec2();
    }
    around.radius
}

/// Returns the center of a circle of `radius` that touches both `b` and `a`.
fn place(b: Circle, a: Circle, radius: f64) -> Point {
    let (dx, dy) = (b.center.x - a.center.x, b.center.y - a.center.y);
    let d2 = dx * dx + dy * dy;
    if d2 == 0.0 || d2.is_nan() {
        return Point::new(a.center.x + radius, a.center.y);
    }
    let a2 = (a.radius + radius) * (a.radius + radius);
    let b2 = (b.radius + radius) * (b.radius + radius);
    if a2 > b2 {
        let x = (d2 + b2 - a2) / (2.0 * d2);
        let y = (b2 / d2 - x * x).max(0.0).sqrt();
        Point::new(b.center.x - x * dx - y * dy, b.center.y - x * dy + y * dx)
    } else {
        let x = (d2 + a2 - b2) / (2.0 * d2);
        let y = (a2 / d2 - x * x).max(0.0).sqrt();
        Point::new(a.center.x + x * dx - y * dy, a.center.y + x * dy + y * dx)
    }
}

fn intersects(a: Circle, b: Circle) -> bool {
    let reach = a.radius + b.radius - 1e-6;
    reach > 0.0 && reach * reach > (b.center - a.center).hypot2()
}
