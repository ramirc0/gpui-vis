software_vulkan := "/usr/share/vulkan/icd.d/lvp_icd.json"
# GPUI's SVG renderer loads every font this file names the first time it draws text.
# The gallery's file names one font, which keeps tests and screenshots fast and repeatable.
gallery_fonts := justfile_directory() / "crates/gallery/assets/fonts/fonts.conf"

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

# Open the gallery window.
gallery:
    cargo run -p gallery

# Render every gallery example to a PNG without a display.
shots directory="shots" profile="dev":
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -f "{{software_vulkan}}" ]; then
        export VK_DRIVER_FILES="{{software_vulkan}}"
        export __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json
        export LIBGL_ALWAYS_SOFTWARE=1
    fi
    export FONTCONFIG_FILE="{{gallery_fonts}}"
    cargo run --profile "{{profile}}" -p gallery --no-default-features --features screenshot --bin shots -- "{{directory}}"

# Time each hover page's redraw in an optimized build.
bench: (shots "shots" "release")
