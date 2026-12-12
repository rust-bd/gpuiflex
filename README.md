# gpuiflex

A lightweight desktop flexbox gallery application built with [GPUI](https://crates.io/crates/gpui). It renders a responsive, scrollable flex-wrapped grid of 8 cards inside a custom borderless window with a drag-enabled titlebar, traffic-light window controls, and an embedded application icon.

## Features

- **Responsive Flexbox Layout**: 8 flex-wrapped cards (`flex_grow`, `flex_shrink`, `flex_basis`, `min_w`, `min_h`) that reflow cleanly as the window resizes.
- **Custom Titlebar**: Centered title and embedded logo (`res/snapdragon.png`), draggable titlebar regions, and minimize/maximize/close window controls.
- **Keyboard Shortcut**: Press `Esc` to quit the application.
- **Windows Resource Embedding**: Automatically generates a multi-size `.ico` and embeds application icon and version metadata on Windows builds.

## Prerequisites

- **Rust toolchain** supporting **Rust 2024 edition** (`rustc` 1.85+ and `cargo`). On Ubuntu 22.04, install via [`rustup`](https://rustup.rs/) rather than `apt` (Ubuntu 22.04's packaged `rustc` is too old for Rust 2024).
- **Platform build tools**:
  - **Windows**: Microsoft C++ Build Tools (MSVC) and Windows SDK (for linking GPUI and compiling embedded `.rc` resources via `embed-resource`).
  - **macOS**: Xcode Command Line Tools.
  - **Linux (Ubuntu 22.04)**:
    ```sh
    sudo apt update
    sudo apt install -y \
      build-essential \
      pkg-config \
      libxkbcommon-dev \
      libxkbcommon-x11-dev \
      libfontconfig1 \
      libvulkan1 \
      mesa-vulkan-drivers
    ```
    (`build-essential` provides `g++`, which `freetype-sys` uses to compile vendored FreeType2 because Ubuntu 22.04's `libfreetype-dev` is older than `24.3.18`; `libvulkan1` + a Vulkan driver such as `mesa-vulkan-drivers` and `libfontconfig1` are needed at runtime along with an X11 or Wayland session.)

## Building and Running

Clone the repository and run the Cargo commands from the project root:

```sh
# Check compilation without producing a binary
cargo check

# Build (debug)
cargo build

# Run (debug)
cargo run

# Build (release)
cargo build --release

# Run (release)
cargo run --release
```

### Build Script Behavior

During compilation, [`build.rs`](build.rs) automatically:
1. Resizes [`res/snapdragon.png`](res/snapdragon.png) to `36x36` (`logo_titlebar.png`) in `OUT_DIR` for crisp titlebar rendering.
2. On Windows targets (`CARGO_CFG_TARGET_OS = "windows"`), generates a multi-resolution `app.ico` (`16`, `24`, `32`, `48`, `64`, `128`, and `256` px) and embeds it along with `VERSIONINFO` metadata into the executable.

## Project Structure

- [`Cargo.toml`](Cargo.toml) — Package manifest (`edition = "2024"`), dependencies (`gpui`, `embed-resource`, `image`), and `[patch.crates-io]` override for `xattr`.
- [`patches/xattr`](patches/xattr) — Patched `xattr` `0.2.3` crate using `libc::ENODATA` on Linux/Android so `gpui` `0.2.2` compiles against `libc` `>= 0.2.190`.
- [`build.rs`](build.rs) — Asset preprocessing and Windows resource embedding.
- [`src/main.rs`](src/main.rs) — Application entry point, custom titlebar, and flexbox card layout.
- [`res/snapdragon.png`](res/snapdragon.png) — Source image used for the titlebar logo and Windows executable icon.
