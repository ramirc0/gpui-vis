# gpui-vis

Low-level visualization components for [GPUI](https://www.gpui.rs), modeled on [visx](https://airbnb.io/visx).

![An area chart of a stock price with a tooltip under the pointer](https://raw.githubusercontent.com/ramirc0/gpui-vis/main/crates/gallery/goldens/xy-chart-hover.png)

## Description

gpui-vis supplies the parts of a chart and leaves the composition to you. It has scales, shape generators, axes, grids, legends, tooltips, annotations, brush, lasso and zoom. It also lays out hierarchies as trees, dendrograms, treemaps, circle packings and partitions. Flows become sankey and chord diagrams. Samples become bins, box summaries and density curves, and color ramps turn numbers into colors. Measured words pack into a word cloud. The math is ported from d3 together with d3's tests.

A chart is one element and one closure. The closure receives a `Frame`, builds scales from the frame's size and draws.

```rust
use gpui_vis::{Curve, Margin, Stroke, axis, chart, grid, scale, shape};

let closes = [93.2, 95.4, 98.8, 99.9, 99.5];
let element = chart(move |frame| {
    let margin = Margin { top: 16.0, right: 16.0, bottom: 36.0, left: 48.0 };
    let mut plot = frame.inset(margin);
    let x = scale::Linear::new([0.0, 4.0], plot.x_range());
    let y = scale::Linear::new(closes, plot.y_range()).nice();
    let points = closes.iter().enumerate().map(|(day, close)| (x.at(day as f64), y.at(*close)));

    plot.draw(grid::rows(&y));
    plot.stroke(shape::line(points, Curve::MonotoneX), Stroke::new(gpui::blue()).width(2.0));
    plot.draw(axis::bottom(&x));
    plot.draw(axis::left(&y).title("Close"));
});
```

`XyChart` covers the common case. It picks the scales from the data, measures its margins from the tick labels, draws the axes and shows a tooltip under the pointer.

```rust
use gpui::Styled;
use gpui_vis::{Curve, Series, XyChart, jiff};

let day = |date: &str, close: f64| (date.parse::<jiff::Timestamp>().expect("a timestamp"), close);
let stock = [day("2024-01-02T00:00:00Z", 185.6), day("2024-01-03T00:00:00Z", 184.3)];
let element = XyChart::new()
    .series(Series::area("Close", stock).curve(Curve::MonotoneX))
    .y_title("Close")
    .size_full();
```

The workspace has three crates.

| Crate | Holds |
| --- | --- |
| `gpui-vis-layout` | Scales, number formats, shapes, stacks, pies, hierarchies, sankey and chord layouts, word clouds, bins and statistics, Delaunay and Voronoi, zoom, brush and lasso math. It does not depend on GPUI. |
| `gpui-vis` | The chart element, `Frame`, axes, grids, labels, legends, tooltips, annotations, gestures, color palettes and `XyChart`. It re-exports the layout crate. |
| `gallery` | One page per chart type, as a window or as PNG files. |

## Getting Started

### Dependencies

* A stable Rust toolchain with the 2024 edition. The code is built with Rust 1.100.
* GPUI from crates.io as `gpui-pre`, pinned at `=0.3.15`.
* [just](https://github.com/casey/just), to run the recipes.
* On Linux, the windowed gallery links `xkbcommon` and `xkbcommon-x11`. The screenshot tool needs a Vulkan driver. Mesa's lavapipe works without a GPU.

### Installing

gpui-vis is not on crates.io yet. Copy or clone the repository and depend on the crate by path. GPUI MUST be renamed to `gpui`.

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.15" }
gpui-vis = { path = "../gpui-vis/crates/gpui-vis" }
```

### Executing program

* Open the gallery window. Each page's source is in `crates/gallery/src/examples/`.
```sh
just gallery
```
* Render every gallery page to `shots/*.png` without a display.
```sh
just shots
```
* Format, lint, build the docs and run the tests.
```sh
just check
```
* Read the API docs.
```sh
cargo doc --no-deps -p gpui-vis --open
```

## Help

* Charts built in a loop share one call site. Give each its own `id`, or they share pointer state.
* A chart that reads `frame.pointer()` redraws its view on every pointer move. Put a chart with much data in its own entity.
* GPUI sorts every segment of a path into tiles on each paint. Pass a long line through `shape::thinned` first, and fill many dots of one color as one `shape::merged` path.
* GPUI takes every shape anew on each frame, at about 0.4 µs per dot. Past some 20,000 dots, make a `Raster` with `Frame::rasterized_dots`, keep it in the view, and draw it each frame. Make it again when the data, the scales or the size change.
* Turned text, such as the title of a left axis, goes through GPUI's SVG renderer. It appears once the renderer has loaded the system fonts, and it does not see fonts added at run time.
* `scale::Time::new` and `XyChart` read time in the system's zone. Use `scale::Time::utc` or `XyChart::time_zone` for another.
* A debug build redraws 10 to 20 times slower than a release build. Judge speed with `just bench`.

## Authors

Christian Ramirez

## Version History

See [CHANGELOG.md](CHANGELOG.md).

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details. [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) holds the notices for ported code, data and the bundled font.

## Acknowledgments

* [visx](https://github.com/airbnb/visx), for the API model and the sample data.
* [d3](https://github.com/d3), for the algorithms and their tests.
* [GPUI](https://github.com/zed-industries/zed) and [gpui-kit](https://github.com/longbridge/gpui-kit), for the rendering model and working examples of plot elements.
