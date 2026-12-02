//! After d3-hierarchy's `pack/enclose.js`, the Matoušek-Sharir-Welzl algorithm.

use kurbo::{Circle, Point};

use crate::lcg::Lcg;

/// Returns the smallest circle that holds every one of `circles`, or `None`
/// for an empty slice. Circles that are not finite are left out.
///
/// # Panics
///
/// Panics if rounding error keeps the search from finding a circle. d3
/// throws there.
///
/// # Examples
///
/// ```
/// use gpui_vis_layout::hierarchy::enclose;
/// use gpui_vis_layout::kurbo::Circle;
///
/// let around = enclose(&[Circle::new((0.0, 0.0), 1.0), Circle::new((4.0, 0.0), 1.0)]);
/// assert_eq!(around, Some(Circle::new((2.0, 0.0), 3.0)));
/// assert_eq!(enclose(&[]), None);
/// ```
pub fn enclose(circles: &[Circle]) -> Option<Circle> {
    let is_finite = |circle: &&Circle| circle.center.is_finite() && circle.radius.is_finite();
    let circles: Vec<Circle> = circles.iter().filter(is_finite).copied().collect();
    enclose_shuffled(circles, &mut Lcg::new(1))
}

pub(super) fn enclose_shuffled(mut circles: Vec<Circle>, random: &mut Lcg) -> Option<Circle> {
    random.shuffle(&mut circles);
    let mut basis: Vec<Circle> = Vec::new();
    let mut around: Option<Circle> = None;
    let mut at = 0;
    while at < circles.len() {
        let circle = circles[at];
        if around.is_some_and(|around| encloses_weak(around, circle)) {
            at += 1;
        } else {
            basis = extend_basis(&basis, circle);
            around = Some(enclose_basis(&basis));
            at = 0;
        }
    }
    around
}

fn extend_basis(basis: &[Circle], circle: Circle) -> Vec<Circle> {
    if encloses_weak_all(circle, basis) {
        return vec![circle];
    }
    for &one in basis {
        if encloses_not(circle, one) && encloses_weak_all(enclose_two(one, circle), basis) {
            return vec![one, circle];
        }
    }
    for (at, &one) in basis.iter().enumerate() {
        for &other in &basis[at + 1..] {
            if encloses_not(enclose_two(one, other), circle)
                && encloses_not(enclose_two(one, circle), other)
                && encloses_not(enclose_two(other, circle), one)
                && encloses_weak_all(enclose_three(one, other, circle), basis)
            {
                return vec![one, other, circle];
            }
        }
    }
    panic!("no circle encloses {basis:?} and {circle:?}");
}

fn encloses_not(a: Circle, b: Circle) -> bool {
    let slack = a.radius - b.radius;
    slack < 0.0 || slack * slack < (b.center - a.center).hypot2()
}

fn encloses_weak(a: Circle, b: Circle) -> bool {
    let slack = a.radius - b.radius + a.radius.max(b.radius).max(1.0) * 1e-9;
    slack > 0.0 && slack * slack > (b.center - a.center).hypot2()
}

fn encloses_weak_all(a: Circle, basis: &[Circle]) -> bool {
    basis.iter().all(|&b| encloses_weak(a, b))
}

fn enclose_basis(basis: &[Circle]) -> Circle {
    match *basis {
        [a] => a,
        [a, b] => enclose_two(a, b),
        [a, b, c] => enclose_three(a, b, c),
        _ => unreachable!("a basis holds one to three circles"),
    }
}

fn enclose_two(a: Circle, b: Circle) -> Circle {
    let (x1, y1, r1) = (a.center.x, a.center.y, a.radius);
    let (x2, y2, r2) = (b.center.x, b.center.y, b.radius);
    let (x21, y21, r21) = (x2 - x1, y2 - y1, r2 - r1);
    let l = (x21 * x21 + y21 * y21).sqrt();
    Circle::new(
        Point::new(
            (x1 + x2 + x21 / l * r21) / 2.0,
            (y1 + y2 + y21 / l * r21) / 2.0,
        ),
        (l + r1 + r2) / 2.0,
    )
}

fn enclose_three(a: Circle, b: Circle, c: Circle) -> Circle {
    let (x1, y1, r1) = (a.center.x, a.center.y, a.radius);
    let (x2, y2, r2) = (b.center.x, b.center.y, b.radius);
    let (x3, y3, r3) = (c.center.x, c.center.y, c.radius);
    let (a2, a3) = (x1 - x2, x1 - x3);
    let (b2, b3) = (y1 - y2, y1 - y3);
    let (c2, c3) = (r2 - r1, r3 - r1);
    let d1 = x1 * x1 + y1 * y1 - r1 * r1;
    let d2 = d1 - x2 * x2 - y2 * y2 + r2 * r2;
    let d3 = d1 - x3 * x3 - y3 * y3 + r3 * r3;
    let ab = a3 * b2 - a2 * b3;
    let xa = (b2 * d3 - b3 * d2) / (ab * 2.0) - x1;
    let xb = (b3 * c2 - b2 * c3) / ab;
    let ya = (a3 * d2 - a2 * d3) / (ab * 2.0) - y1;
    let yb = (a2 * c3 - a3 * c2) / ab;
    let qa = xb * xb + yb * yb - 1.0;
    let qb = 2.0 * (r1 + xa * xb + ya * yb);
    let qc = xa * xa + ya * ya - r1 * r1;
    let r = -(if qa.abs() > 1e-6 {
        (qb + (qb * qb - 4.0 * qa * qc).sqrt()) / (2.0 * qa)
    } else {
        qc / qb
    });
    Circle::new(Point::new(x1 + xa + xb * r, y1 + ya + yb * r), r)
}
