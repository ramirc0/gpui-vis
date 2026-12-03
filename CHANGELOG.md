# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `Drag::pressed_with` and `LassoDrag::pressed_with`, the modifier keys held when the button went down.
- `raster::Levels::kept`, the part of the points that a test holds, with its levels. A selection of millions of points costs one test per point.

### Changed

- A drag pressed with shift no longer pans in `Frame::on_zoom` and `Frame::on_zoom_along`, so a lasso can take it on the same frame.
- `raster::Levels` makes its levels on as many threads as the rest of the raster code uses. It used to start one per level.
- `raster::Dots::new` and `raster::Levels` sort on several threads. `Dots::new` now needs what a point carries to be `Copy + Send + Sync`.

## [0.1.0] - 2026-12-02

### Added

- `gpui-vis-layout`, the math without GPUI. Each module is ported from d3 with d3's tests.
  - Scales: `Linear`, `Log`, `Pow`, `Symlog`, `Radial`, `Time`, `Band`, `Ordinal`, `Threshold`, `Sequential` and `Diverging`.
  - Number formats after d3-format.
  - Shapes: lines and areas over 20 curves, sectors, pies, stacks, symbols, links and the difference of two lines.
  - `shape::thinned`, which keeps at most four points per pixel column of a long line, and `shape::merged`, which joins many shapes into one path.
  - Hierarchies: tree, cluster, treemap, circle packing and partition.
  - Flows: sankey and chord layouts.
  - Statistics: bins, quantiles, box summaries, density curves and `stats::Density2d`, the 2D density of R's `MASS::kde2d`.
  - Delaunay triangulation and Voronoi cells.
  - `search::PointGrid`, which finds the points near an area without a look at the rest.
  - Zoom transforms and a one-dimensional brush. `zoom::Transform` can stop at a scale limit and at the content's edges. `zoom::PlaneZoom` has a scale per axis.
  - `raster::Coverage`, `raster::Painting` and `raster::Cells`, which make the pixels of dots and of grids of cells without a window. `Cells` holds numbers with coarser copies of itself, so a grid of hundreds of millions of cells paints in the time its pixels take. `raster::Ramp` colors it, and `raster::Aggregate` picks the mean, the greatest or the least of the cells in a pixel. `raster::Dots` holds points sorted by y, which `Coverage::add_dots` and `Painting::add_dots` paint for any view on several threads. `raster::Levels` adds coarser stand-ins where points crowd, so that `add_levels` paints twenty million points in the time of one million.
  - A word cloud of rectangles after d3-cloud.
  - `lasso::Lasso`, a polygon drawn around marks. It tells whether a point is inside and finds the points it holds through a `PointGrid`.
- `gpui-vis`, the GPUI components.
  - `chart`, an element that draws through a `Frame` in a closure.
  - Axes, grids, labels, legends, tooltips and annotations.
  - `Frame::kept`, which keeps a value such as a layout or a path until its key changes, so a redraw for the pointer does not compute it again.
  - `Frame::on_lasso`, which draws a lasso along a drag and reports it, to select marks by drawing around them.
  - Click, drag, zoom and brush gestures. `Frame::on_zoom_along` zooms and pans one axis or both, so a scroll over an axis can act on that axis alone.
  - Color palettes and ramps, with light and dark themes.
  - Rasters, for charts with more marks than pixels: `Frame::rasterized_dots`, `Frame::rasterized_colored_dots` and `Frame::rasterized_cells` draw any number of dots or cells as one image, a `Raster`.
  - `Frame::rasterized` turns pixels made on any thread into a `Raster`, and `Raster::stretched_over` draws an image at another size until the next one is ready.
  - The `palette::spectral` ramp. With `stats::Density2d` and colored dots it draws a scatter plot colored by density.
- A gallery with one page per chart type, as a window or as PNG files.

[Unreleased]: https://github.com/ramirc0/gpui-vis/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ramirc0/gpui-vis/releases/tag/v0.1.0
