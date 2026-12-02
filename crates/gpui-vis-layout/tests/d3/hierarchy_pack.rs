//! Ported from d3-hierarchy v3.1.3 `test/pack/`: `deterministic-test.js`,
//! `enclose-test.js`, `flare-test.js` and `siblings-test.js`.
//!
//! `flare-pack.json` is read from `data/flare-pack.csv`, which
//! `data/fixtures.mjs` writes.

use gpui_vis_layout::hierarchy::{Hierarchy, Pack, enclose, pack_siblings};
use gpui_vis_layout::kurbo::Circle;

use crate::support::{Datum, hundredths, table};

// deterministic-test.js

#[test]
fn pack_is_deterministic() {
    let data = Datum::branch(
        [41, 41, 11, 11, 4, 4].map(|count| Datum::leaves(std::iter::repeat_n(0.0, count))),
    );
    let pack = || {
        let hierarchy = Hierarchy::new(&data, |datum| &datum.children).count();
        Pack::new((100.0, 100.0)).padding(0.0).circles(&hierarchy)
    };
    let first = pack();
    for _ in 0..40 {
        assert_eq!(pack(), first);
    }
}

// enclose-test.js

#[test]
fn enclose_handles_a_tricky_case() {
    assert_eq!(
        enclose(&[
            Circle::new((14.5, 48.5), 7.585),
            Circle::new((9.5, 79.5), 2.585),
            Circle::new((15.5, 73.5), 8.585),
        ]),
        Some(Circle::new(
            (12.80193548387092, 61.59615384615385),
            20.790781637717107
        ))
    );
}

// flare-test.js

#[test]
fn flare_produces_the_expected_result() {
    let data = Datum::case("flare");
    let hierarchy = data.hierarchy();
    let circles = Pack::new((960.0, 960.0)).circles(&hierarchy);
    let expected = table("flare-pack.csv");
    assert_eq!(expected.len(), circles.len());
    // The file lists each parent before its children, in their order.
    for (node, row) in hierarchy.root().preorder().zip(&expected) {
        let id = &node.data().name;
        assert_eq!(*id, row[0]);
        let circle = circles[node.index()];
        let expected = [1, 2, 3].map(|column| hundredths(row[column].parse().expect("a number")));
        assert_eq!(
            [circle.center.x, circle.center.y, circle.radius].map(hundredths),
            expected,
            "{id}"
        );
    }
}

// siblings-test.js

fn intersects_any(circles: &[Circle]) -> bool {
    let intersects = |a: &Circle, b: &Circle| {
        let reach = a.radius + b.radius - 1e-6;
        let apart = b.center - a.center;
        reach > 0.0 && reach * reach > apart.hypot2()
    };
    circles
        .iter()
        .enumerate()
        .any(|(at, a)| circles[at + 1..].iter().any(|b| intersects(a, b)))
}

/// Calls `visit` with every order of `items`, as d3's `permute` does.
fn permute(items: &mut [f64], count: usize, visit: &mut impl FnMut(&[f64])) {
    if count == 1 {
        return visit(items);
    }
    for at in 0..count - 1 {
        permute(items, count - 1, visit);
        items.swap(if count % 2 == 1 { 0 } else { at }, count - 1);
    }
    permute(items, count - 1, visit);
}

#[track_caller]
fn assert_every_order_packs<const N: usize>(values: [f64; N]) {
    let mut radii = values.map(f64::sqrt);
    permute(&mut radii, N, &mut |radii| {
        let circles = pack_siblings(radii.iter().copied());
        assert!(!intersects_any(&circles), "{radii:?}");
    });
}

#[test]
fn siblings_produces_a_non_overlapping_layout() {
    assert_every_order_packs([100.0, 200.0, 500.0, 70.0, 3.0]);
    assert_every_order_packs([3.0, 30.0, 50.0, 400.0, 600.0]);
    assert_every_order_packs([1.0, 1.0, 3.0, 30.0, 50.0, 400.0, 600.0]);
    let by_radius: [&[f64]; 5] = [
        &[
            0.24155803737254639,
            0.06349736576607135,
            0.4721808601742349,
            0.7469141449305542,
            1.6399276349079663,
        ],
        &[
            0.3371386860049076,
            58.65337373332081,
            2.118883785686244,
            1.7024669121097333,
            5.834919697833051,
            8.949453403094978,
            6.792586534702093,
            105.30490014617664,
            6.058936212213754,
            0.9535722042975694,
            313.7636051642043,
        ],
        &[
            6.26551789195159,
            1.707773433636342,
            9.43220282933871,
            9.298909705475646,
            5.753163715613753,
            8.882383159012575,
            0.5819319661882536,
            2.0234859171687747,
            2.096171518434433,
            9.762727931304937,
        ],
        &[
            9.153035316963035,
            9.86048622524424,
            8.3974499571329,
            7.8338007571397865,
            8.78260490259886,
            6.165829618300345,
            7.134819943097564,
            7.803701771392344,
            5.056638985134191,
            7.424601077645588,
            8.538658023474753,
            2.4616388562274896,
            0.5444633747829343,
            9.005740508584667,
        ],
        &[
            2.23606797749979,
            52.07088264296293,
            5.196152422706632,
            20.09975124224178,
            357.11557267679996,
            4.898979485566356,
            14.7648230602334,
            17.334875731491763,
        ],
    ];
    for radii in by_radius {
        assert!(!intersects_any(&pack_siblings(radii.iter().copied())));
    }
    let by_value = [
        2.0, 9071.0, 79.0, 51.0, 325.0, 867.0, 546.0, 19773.0, 371.0, 16.0, 165781.0, 10474.0,
        6928.0, 40201.0, 31062.0, 14213.0, 8626.0, 12.0, 299.0, 1075.0, 98918.0, 4738.0, 664.0,
        2694.0, 2619.0, 51237.0, 21431.0, 99.0, 5920.0, 1117.0, 321.0, 519162.0, 33559.0, 234.0,
        4207.0,
    ];
    assert!(!intersects_any(&pack_siblings(by_value.map(f64::sqrt))));
}

#[test]
fn siblings_can_pack_a_circle_with_a_tiny_radius() {
    let circles = pack_siblings([
        0.5672035864083508,
        0.6363498687452267,
        0.5628456216244132,
        1.5619458670239148,
        1.5658933259424268,
        0.9195955097595698,
        0.4747083763630309,
        0.38341282734497434,
        1.3475593361729394,
        0.7492342961633259,
        1.0716990115071823,
        0.31686823341701664,
        2.8766442376551415e-7,
    ]);
    assert!(!intersects_any(&circles));
}

#[test]
fn siblings_accepts_large_circles() {
    assert_eq!(
        pack_siblings([1e11, 1.0, 1.0]),
        [
            Circle::new((0.0, 0.0), 1e11),
            Circle::new((1e11 + 1.0, 0.0), 1.0),
            Circle::new((1e11 + 1.0, 2.0), 1.0),
        ]
    );
    assert_eq!(
        pack_siblings([1e16, 1.0, 1.0]),
        [
            Circle::new((0.0, 0.0), 1e16),
            Circle::new((1e16 + 1.0, 0.0), 1.0),
            Circle::new((1e16 + 1.0, 2.0), 1.0),
        ]
    );
}
