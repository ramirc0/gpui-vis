// Writes the expected values that the cloud tests read.
//
// cloud.csv holds where d3-cloud v2.0.1 places opaque rectangles. d3-cloud
// collides bitmaps of rendered text. The port collides rectangles, and an
// opaque image is the sprite whose bitmap is a rectangle. The canvas below
// paints every pixel that an image touches, as upstream's test canvas does.
//
// Run: node cloud.mjs <directory that holds the d3 clones>
import {writeFileSync} from "node:fs";
import {pathToFileURL} from "node:url";

const clones = pathToFileURL(process.argv[2] + "/").href;
const {default: CloudLayout} = await import(`${clones}jasondavies-d3-cloud/src/index.js`);

function canvas() {
  let draws = [];
  let origin = [0, 0];
  const saved = [];
  const context = {
    clearRect: () => (draws = []),
    save: () => saved.push(origin),
    restore: () => (origin = saved.pop()),
    translate: (x, y) => (origin = [origin[0] + x, origin[1] + y]),
    drawImage: (_image, x, y, width, height) => draws.push([origin[0] + x, origin[1] + y, width, height]),
    getImageData(_x, _y, width, height) {
      const data = new Uint8ClampedArray(width * height * 4);
      for (const [x, y, w, h] of draws) {
        for (let row = Math.max(0, Math.floor(y)); row < Math.min(height, Math.ceil(y + h)); row++) {
          for (let column = Math.max(0, Math.floor(x)); column < Math.min(width, Math.ceil(x + w)); column++) {
            data[(row * width + column) * 4 + 3] = 255;
          }
        }
      }
      return {data};
    },
  };
  return {width: 1, height: 1, getContext: () => context};
}

// The generator of upstream's tests, which is also d3-random's lcg.
function lcg(seed) {
  let state = seed >>> 0;
  return () => (state = (state * 1664525 + 1013904223) >>> 0) / 0x100000000;
}

function sizes(count, seed, [widest, tallest]) {
  const random = lcg(seed);
  // Shrinking sizes, as a cloud sorted by weight has.
  return Array.from({length: count}, (_, i) => {
    const scale = 1 - (0.8 * i) / count;
    return [1 + Math.floor(random() * widest * scale), 1 + Math.floor(random() * tallest * scale)];
  });
}

const cases = {
  squares: {size: [64, 64], words: Array.from({length: 12}, () => [10, 10])},
  mixed: {size: [400, 300], words: sizes(60, 11, [120, 40])},
  turned: {size: [300, 400], words: sizes(60, 12, [40, 120])},
  wide: {size: [600, 60], words: sizes(40, 13, [90, 30])},
  tall: {size: [60, 600], words: sizes(40, 14, [30, 90])},
  crowded: {size: [100, 100], words: sizes(50, 15, [60, 30])},
  halves: {size: [250.5, 99.5], words: sizes(30, 16, [70, 25])},
};

const rows = ["case,spiral,seed,width,height,word_width,word_height,x,y"];
for (const [name, {size, words}] of Object.entries(cases)) {
  for (const spiral of ["archimedean", "rectangular"]) {
    for (const seed of [1, 2, 3]) {
      const layout = new CloudLayout().canvas(canvas).size(size).overflow(false).random(lcg(seed)).strategy(spiral);
      for (const [width, height] of words) {
        const placed = layout.place(layout.getSprite({width, height}));
        rows.push([name, spiral, seed, ...size, width, height, placed?.x ?? "", placed?.y ?? ""].join(","));
      }
    }
  }
}
writeFileSync(new URL("cloud.csv", import.meta.url), rows.join("\n") + "\n");
