//! Tests ported from d3. Each module names its upstream file and tag.

#![allow(
    clippy::approx_constant,
    clippy::excessive_precision,
    reason = "d3's expected values are copied as written"
)]

mod support;

mod array_bin;
mod array_bisector;
mod array_nice;
mod array_quantile;
mod array_tick_increment;
mod array_tick_step;
mod array_ticks;
mod array_variance;
mod chord_chord;
mod chord_ribbon;
mod cloud_regression;
mod delaunay_delaunay;
mod delaunay_voronoi;
mod format_format;
mod format_precision;
mod format_types;
mod hierarchy_cluster;
mod hierarchy_node;
mod hierarchy_pack;
mod hierarchy_partition;
mod hierarchy_tree;
mod hierarchy_treemap;
mod sankey_sankey;
mod scale_band;
mod scale_linear;
mod scale_log;
mod scale_ordinal;
mod scale_pow;
mod scale_quantile;
mod scale_quantize;
mod scale_radial;
mod scale_sequential;
mod scale_symlog;
mod scale_threshold;
mod scale_tick_format;
mod scale_time;
mod shape_arc;
mod shape_area;
mod shape_curve_basis;
mod shape_curve_bump;
mod shape_curve_bundle;
mod shape_curve_cardinal;
mod shape_curve_catmull_rom;
mod shape_curve_monotone;
mod shape_curve_natural;
mod shape_curve_step;
mod shape_line;
mod shape_link;
mod shape_pie;
mod shape_radial;
mod shape_stack;
mod shape_symbol;
mod zoom_transform;
