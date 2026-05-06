# GEMINI Context: unsid

`unsid` is a Rust-based CLI tool that converts Commodore 64 SID music files into "faux-stereo" WAV files. It achieves this by rendering the same SID data through two independent emulation engines simultaneously: one emulating the **MOS 6581** (left channel) and the other the **MOS 8580** (right channel).

## Project Overview

- **Purpose**: Create organic stereo width from mono SID files by leveraging timbral differences between SID chip models (filter saturation, DC offset, etc.).
- **Main Technologies**:
  - **Rust**: Primary language.
  - **libsidplayfp**: The core emulation library (accessed via `sidplayfp-sys` FFI bindings).
  - **hound**: Pure-Rust WAV encoding.
  - **clap**: CLI argument parsing.
## Architecture

- The application initializes two `SidPlayFp` engines.
- Both engines load the same `SidTune` data but are configured with different `SidConfig` models (`MOS6581` vs `MOS8580`).
- Samples are rendered in chunks, interleaved (L/R) for stereo, or written to separate files in stems mode.
- **Song Length Detection**: Uses the `createMD5New` method from `libsidplayfp` to lookup song lengths in `Songlengths.txt`.
- **Database Fallback**: Prompts to download `Songlengths.txt` from HVSC if missing.
- **Local Bindings**: Uses a local `sidplayfp-sys` crate with a custom C wrapper and `bindgen` to link against the system `libsidplayfp`.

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
- **Test**: (No automated tests currently identified in the codebase)

## Development Conventions

- **FFI Usage**: The project makes extensive use of `unsafe` blocks for FFI calls to `libsidplayfp`. Memory management is handled via the `Engine` struct which implements `Drop` to ensure C++ objects are deleted.
- **Error Handling**: Uses `anyhow` for ergonomic error propagation and context.
- **Path Handling**: Root-level `main.rs` appears to be a duplicate of `src/main.rs`. Future development should prioritize `src/main.rs`.
- **Style**: Adheres to standard Rust formatting and idiom. Uses `clap`'s derive macro for CLI definitions.

## Roadmap

- ✅ Use songlength file to detect song length instead of 5 minutes default
- ✅ Stems mode: output individual channels as separate files
- ✅ Digiboost support for 8580

## Project Structure
- `src/main.rs`: Entry point and core logic.
- `Cargo.toml`: Project metadata and dependencies.
- `README.md`: Comprehensive user documentation and technical background.
