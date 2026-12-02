// Writes the expected values that the sankey and chord tests read.
//
// sankey.csv holds what d3-sankey v0.12.3 computes for each graph in
// graphs.csv. Upstream's only test is skipped and its fixtures are stale.
// chords.csv and ribbons.csv hold what d3-chord v3.0.2 computes for each
// matrix in matrices.csv. Upstream tests two undirected layouts and no path.
//
// Run: node flows.mjs <directory that holds the d3 clones>
import {readFileSync, writeFileSync} from "node:fs";
import {registerHooks} from "node:module";
import {pathToFileURL} from "node:url";

const clones = pathToFileURL(process.argv[2] + "/").href;
const array = (name) => `export {default as ${name}} from "${clones}d3-d3-array/src/${name}.js";`;
// d3-array imports internmap, which is not cloned. The three functions that d3-sankey uses do not.
const modules = {
  "d3-array": "data:text/javascript," + encodeURIComponent(["max", "min", "sum"].map(array).join("\n")),
  "d3-path": `${clones}d3-d3-path/src/index.js`,
};
registerHooks({
  resolve: (specifier, context, next) =>
    specifier in modules ? {url: modules[specifier], shortCircuit: true} : next(specifier, context),
});

const {default: sankey} = await import(`${clones}d3-d3-sankey/src/sankey.js`);
const align = await import(`${clones}d3-d3-sankey/src/align.js`);
const {default: chord, chordDirected, chordTranspose} = await import(`${clones}d3-d3-chord/src/chord.js`);
const {default: ribbon, ribbonArrow} = await import(`${clones}d3-d3-chord/src/ribbon.js`);

const here = (name) => new URL(name, import.meta.url);
const table = (name) => readFileSync(here(name), "utf8").trim().split("\n").slice(1).map((line) => line.split(","));
const grouped = (rows) => Map.groupBy(rows, (row) => row[0]);

const sized = () => sankey().size([960, 500]);
const sankeys = {
  justify: sized().nodeWidth(15).nodePadding(10),
  left: sized().nodeAlign(align.left),
  right: sized().nodeAlign(align.right),
  center: sized().nodeAlign(align.center),
  tight: sized().nodeWidth(30).nodePadding(0).iterations(32),
  still: sized().iterations(0),
};
const flows = ["graph,layout,kind,numbers"];
for (const [name, rows] of grouped(table("graphs.csv"))) {
  for (const [layout, compute] of Object.entries(sankeys)) {
    const graph = compute({
      nodes: Array.from({length: +rows[0][1]}, () => ({})),
      links: rows.map(([, , source, target, value]) => ({source: +source, target: +target, value: +value})),
    });
    for (const d of graph.nodes) {
      flows.push([name, layout, "node", d.x0, d.y0, d.x1, d.y1, d.value, d.depth, d.height, d.layer].join(","));
    }
    for (const d of graph.links) flows.push([name, layout, "link", d.width, d.y0, d.y1].join(","));
  }
}
writeFileSync(here("sankey.csv"), flows.join("\n") + "\n");

const ascending = (a, b) => a - b;
const descending = (a, b) => b - a;
const chords = {
  plain: chord(),
  padded: chord().padAngle(0.05).sortSubgroups(descending),
  sorted: chord().sortGroups(descending).sortSubgroups(ascending).sortChords(descending),
  directed: chordDirected().padAngle(0.02),
  directed_sorted: chordDirected().sortGroups(ascending).sortSubgroups(descending).sortChords(ascending),
  transposed: chordTranspose().padAngle(0.1).sortGroups(ascending),
};
const ribbons = {
  ribbon: ribbon().radius(240),
  padded: ribbon().radius(240).padAngle(0.1),
  arrow: ribbonArrow().radius(240),
  long_arrow: ribbonArrow().radius(200).headRadius(30).padAngle(0.02),
};
const span = (d) => [d.index, d.startAngle, d.endAngle, d.value];
const angles = ["matrix,layout,kind,numbers"];
const paths = ["matrix,layout,ribbon,path"];
for (const [name, rows] of grouped(table("matrices.csv"))) {
  const matrix = rows.map((row) => row.slice(1).map(Number));
  for (const [layout, compute] of Object.entries(chords)) {
    const result = compute(matrix);
    for (const d of result.groups) angles.push([name, layout, "group", ...span(d)].join(","));
    for (const d of result) {
      angles.push([name, layout, "chord", ...span(d.source), ...span(d.target)].join(","));
      for (const [kind, draw] of Object.entries(ribbons)) paths.push([name, layout, kind, draw(d)].join(","));
    }
  }
}
writeFileSync(here("chords.csv"), angles.join("\n") + "\n");
writeFileSync(here("ribbons.csv"), paths.join("\n") + "\n");
