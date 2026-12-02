// Writes the expected values that the hierarchy tests read.
//
// layouts.csv holds what d3-hierarchy v3.1.3 computes for `tree`, `cluster`
// and `partition`, which have no upstream tests. Its rows are in the order of
// `root.descendants()`. The flare-*.csv files are upstream's
// test/data/flare-*.json, one row per node, in the order of the JSON.
//
// Run: node fixtures.mjs <path to the d3-hierarchy clone>
import {readFileSync, writeFileSync} from "node:fs";

const d3 = process.argv[2];
const {stratify, tree, cluster, partition} = await import(`${d3}/src/index.js`);
const here = (name) => new URL(name, import.meta.url);

const table = (name) => readFileSync(here(name), "utf8").trim().split("\n").slice(1).map((line) => line.split(","));

const rooted = (rows, sorted) => () => {
  const root = stratify()
    .parentId((d) => { const i = d.id.lastIndexOf("."); return i >= 0 ? d.id.slice(0, i) : null; })(rows)
    .sum((d) => d.value);
  return sorted ? root.sort((a, b) => b.value - a.value || a.data.id.localeCompare(b.data.id)) : root;
};

const cases = {flare: rooted(table("flare.csv").map(([id, value]) => ({id, value})), true)};
for (const name of new Set(table("shapes.csv").map((row) => row[0]))) {
  const rows = table("shapes.csv").filter((row) => row[0] === name).map(([, id, value]) => ({id, value}));
  cases[name] = rooted(rows, false);
}

const points = (root) => root.descendants().map((d) => [d.x, d.y]);
const rects = (root) => root.descendants().map((d) => [d.x0, d.y0, d.x1, d.y1]);
const layouts = {
  tree: (root) => points(tree().size([960, 500])(root)),
  tree_node_size: (root) => points(tree().nodeSize([10, 40])(root)),
  cluster: (root) => points(cluster().size([960, 500])(root)),
  cluster_node_size: (root) => points(cluster().nodeSize([10, 40])(root)),
  partition: (root) => rects(partition().size([960, 500])(root)),
  partition_padded: (root) => rects(partition().size([960, 500]).padding(2).round(true)(root)),
};

const lines = ["case,layout,numbers"];
for (const [name, root] of Object.entries(cases)) {
  for (const [layout, compute] of Object.entries(layouts)) {
    for (const numbers of compute(root())) lines.push([name, layout, ...numbers].join(","));
  }
}
writeFileSync(here("layouts.csv"), lines.join("\n") + "\n");

const flattened = (file, columns) => {
  const lines = ["id," + columns.join(",")];
  (function visit(node, prefix) {
    const id = prefix + node.name;
    lines.push([id, ...columns.map((column) => node[column])].join(","));
    for (const child of node.children ?? []) visit(child, id + ".");
  })(JSON.parse(readFileSync(`${d3}/test/data/${file}.json`, "utf8")), "");
  writeFileSync(here(`${file}.csv`), lines.join("\n") + "\n");
};
flattened("flare-pack", ["x", "y", "r"]);
flattened("flare-phi", ["depth", "value", "x", "y", "dx", "dy"]);
flattened("flare-one", ["depth", "value", "x", "y", "dx", "dy"]);
