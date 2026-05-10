# GEMINI Context: unsid

`unsid` is a Rust-based CLI tool that converts Commodore 64 SID music files into "faux-stereo" WAV files. It achieves this by rendering the same SID data through multiple independent emulation engines simultaneously: using **MOS 6581** and **MOS 8580** models.

## Project Overview

- **Purpose**: Create organic stereo width or isolated stems from mono SID files by leveraging timbral differences between SID chip models (filter saturation, DC offset, etc.).
- **Main Technologies**:
  - **Rust**: Primary language.
  - **libsidplayfp**: The core emulation library (accessed via `sidplayfp-sys` FFI bindings).
  - **hound**: Pure-Rust WAV encoding.
  - **clap**: CLI argument parsing.
## Architecture

- The application initializes multiple `SidPlayFp` engines in parallel.
- Both stereo (2 engines) and stems (6 engines) modes are supported.
- **Song Length Detection**: Uses MD5 lookup in `Songlengths.txt`. If MD5 fails, it falls back to a filename-based lookup.
- **Local Bindings**: Uses a local `sidplayfp-sys` crate with a custom C wrapper and `bindgen`.

## Building and Running

### Requirements
- **libsidplayfp ≥ 2.0**: Must be installed on the system (e.g., `apt install libsidplayfp-dev` or `brew install libsidplayfp`).
- **Rust ≥ 1.70**
- **C++ Toolchain**: Required for building the local `sidplayfp-sys` crate.
- **bindgen**: Required for generating FFI bindings.


### Key Commands
- **Build**: `cargo build --release`
- **Run**: `cargo run -- <INPUT_FILE> [OPTIONS]`
- **Install**: `cargo install --path .`
- **Test**: `cargo test --test integration_test`

## Development Conventions

- **FFI Usage**: The project makes extensive use of `unsafe` blocks for FFI calls to `libsidplayfp`. Memory management is handled via the `Engine` struct which implements `Drop` to ensure C++ objects are deleted.
- **Error Handling**: Uses `anyhow` for ergonomic error propagation and context.
- **Style**: Adheres to standard Rust formatting and idiom. Uses `clap`'s derive macro for CLI definitions.

## Roadmap

- ✅ Use songlength file to detect song length (MD5 + filename fallback)
- ✅ Stems mode: Parallel rendering of individual voices (3x2)
- ✅ Digiboost support for 8580
- ✅ Support `M:SS` duration format
- ⏳ Investigate thread-safety for parallel rendering (rayon) in stems mode
