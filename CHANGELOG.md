# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
  - Zoom transforms and a one-dimensional brush.
  - `raster::Coverage`, a grid that counts the discs over each pixel, and `raster::Painting`, which paints discs of many colors in order.
  - A word cloud of rectangles after d3-cloud.
- `gpui-vis`, the GPUI components.
  - `chart`, an element that draws through a `Frame` in a closure.
  - Axes, grids, labels, legends, tooltips and annotations.
  - Click, drag, zoom and brush gestures.
  - Color palettes and ramps, with light and dark themes.
  - `Frame::rasterized_dots` and `Raster`, which draw any number of dots as one image.
  - `Frame::rasterized_colored_dots`, for dots that each have a color, and the `palette::spectral` ramp. With `stats::Density2d` they draw a scatter plot colored by density.
  - `raster::Cells` and `Frame::rasterized_cells`, which draw a grid of any number of colored cells as one image. `Raster::stretched_over` draws an image at another size while a zoom lasts.
  - `XyChart`, which picks its scales and margins from the series it is given.
- A gallery with one page per chart type, as a window or as PNG files.
