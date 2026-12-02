software_vulkan := "/usr/share/vulkan/icd.d/lvp_icd.json"
# GPUI's SVG renderer loads every font this file names the first time it draws text.
# The gallery's file names one font, which keeps tests and screenshots fast and repeatable.
gallery_fonts := justfile_directory() / "crates/gallery/assets/fonts/fonts.conf"
goldens := justfile_directory() / "crates/gallery/goldens"
# The points of the benchmark-roots page in a screenshot. Empty, so that the page looks the same
# with and without the download. Render it with `just roots=data/roots-tsne.bin shots <directory>`.
roots := ""
roots_parquet := "https://huggingface.co/api/datasets/christopher/roots-tsne-data/parquet/default/train/0.parquet"

default: check

# Format, lint, document and test.
check: format-check lint doc test

format-check:
    cargo fmt --all --check

lint:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy -p gallery --no-default-features --features screenshot --all-targets -- -D warnings

doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p gpui-vis-layout -p gpui-vis

test:
    FONTCONFIG_FILE="{{gallery_fonts}}" cargo test -p gpui-vis-layout -p gpui-vis
    cargo test -p gallery --no-default-features --features screenshot --lib

# Open the gallery window.
gallery:
    cargo run -p gallery

# Open the gallery window built for this machine alone, with every optimization. The first build takes minutes.
gallery-fast:
    RUSTFLAGS="-C target-cpu=native" cargo run --profile fast -p gallery

# Render every gallery example to a PNG without a display.
shots directory="shots" profile="dev" *flags="":
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -f "{{software_vulkan}}" ]; then
        export VK_DRIVER_FILES="{{software_vulkan}}"
        export __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json
        export LIBGL_ALWAYS_SOFTWARE=1
    fi
    export FONTCONFIG_FILE="{{gallery_fonts}}"
    export GALLERY_ROOTS="{{roots}}"
    cargo run --profile "{{profile}}" -p gallery --no-default-features --features screenshot --bin shots -- {{flags}} "{{directory}}"

# Download the points of the benchmark-roots page (112 MB) and pack them into data/ (52 MB).
# Christopher Akiki's t-SNE of the ROOTS corpus, Apache-2.0. Needs curl, duckdb and python3.
roots-data:
    #!/usr/bin/env bash
    set -euo pipefail
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    mkdir -p data
    curl -sSfL -o "$work/roots.parquet" "{{roots_parquet}}"
    duckdb -c "
        create table sizes as
            select language, row_number() over (order by count(*) desc, language) - 1 as number
            from '$work/roots.parquet' group by language;
        copy (select language from sizes order by number)
            to 'data/roots-tsne.languages.txt' (header false, quote '');
        copy (select x, y, number from '$work/roots.parquet' join sizes using (language))
            to '$work/points.csv' (header false);
    "
    # A count, then every x, every y and every language number, as the page reads them.
    python3 -I - "$work/points.csv" data/roots-tsne.bin <<'PYTHON'
    import array, struct, sys
    xs, ys, languages = array.array("f"), array.array("f"), array.array("B")
    with open(sys.argv[1]) as points:
        for point in points:
            x, y, language = point.split(",")
            xs.append(float(x))
            ys.append(float(y))
            languages.append(int(language))
    if sys.byteorder == "big":
        xs.byteswap()
        ys.byteswap()
    with open(sys.argv[2], "wb") as packed:
        packed.write(struct.pack("<I", len(xs)))
        for column in (xs, ys, languages):
            column.tofile(packed)
    PYTHON
    ls -l data/roots-tsne.bin data/roots-tsne.languages.txt

# Time each hover page's redraw in an optimized build.
bench: (shots "shots" "release")

# Render the gallery and compare each page with its tracked golden image.
goldens: (shots "shots" "dev" "--compare" goldens)

# Make the gallery's current look the golden one. Review the images first.
accept:
    rm -f "{{goldens}}"/*.png
    just shots "{{goldens}}"
