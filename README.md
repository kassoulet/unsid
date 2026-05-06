# unsid

**SID → faux-stereo WAV converter**

```
Left  channel  →  MOS 6581  (warm, gritty, classic distortion)
Right channel  →  MOS 8580  (clean, precise, refined filters)
```

`unsid` renders the same Commodore 64 `.sid` file simultaneously through
**two independent emulation engines**, each locked to a different SID chip
model.  The subtle but audible timbral differences between the chips — filter
saturation, waveform DC offset, combined-waveform texture — create an organic
stereo width that simple panning or reverb cannot replicate.

---

## How it works

```
                      ┌─────────────────────────────┐
                      │    SID file (mono data)     │
                      └──────────────┬──────────────┘
                                     │  same bytes
                        ┌────────────┴────────────┐
                        ▼                         ▼
              ┌──────────────────┐    ┌──────────────────┐
              │  sidplayfp       │    │  sidplayfp        │
              │  engine  A       │    │  engine  B        │
              │                  │    │                   │
              │  ReSIDfp         │    │  ReSIDfp          │
              │  MOS 6581        │    │  MOS 8580         │
              │  (forced)        │    │  (forced)         │
              └────────┬─────────┘    └────────┬──────────┘
                       │ i16 mono              │ i16 mono
                       ▼                       ▼
              ┌─────────────────────────────────────────┐
              │         interleave L/R samples          │
              └──────────────────┬──────────────────────┘
                                 ▼
                      stereo 16-bit PCM WAV
```

Each engine gets its own `ReSIDfpBuilder` with `create(1)` (one chip), its
own `SidConfig` with `forceSidModel = true`, and is loaded from the same
`SidTune` pointer (libsidplayfp does not mutate tune data on load).

---

## Requirements

| Requirement | Notes |
|---|---|
| **libsidplayfp ≥ 2.0** | `apt install libsidplayfp-dev` / `brew install libsidplayfp` |
| **Rust ≥ 1.70** | |
| **C++ toolchain** | `g++` or `clang++` (needed by the sys crate's build script) |

---

## Installation

```bash
cargo install --git https://github.com/you/unsid
```

Or from source:

```bash
git clone https://github.com/you/unsid
cd unsid
cargo build --release
# binary at target/release/unsid
```

---

## Usage

```
unsid [OPTIONS] <INPUT>

Arguments:
  <INPUT>   Input .sid (or .mus) file

Options:
  -o, --output <PATH>       Output WAV file  [default: <input>.wav]
  -n, --tune <N>            Sub-tune number (0 = file default)  [default: 0]
  -r, --rate <HZ>           Sample rate in Hz                   [default: 44100]
  -d, --duration <SECS>     Max render length in seconds        [default: 300]
      --chunk <SAMPLES>     Render chunk size                   [default: 4096]
      --filter-6581 <F>     6581 filter curve 0.0–1.0           [default: 0.5]
      --filter-8580 <F>     8580 filter curve 0.0–1.0           [default: 0.5]
  -h, --help
  -V, --version
```

### Examples

```bash
# Quick convert — output is 'song.wav' next to the input
unsid song.sid

# 48 kHz, sub-tune 3, 2 minutes max
unsid -r 48000 -n 3 -d 120 -o out.wav tune.sid

# Exaggerate the chip character difference
unsid --filter-6581 0.8 --filter-8580 0.2 song.sid

# Render all sub-tunes in a loop (bash)
for n in $(seq 1 10); do
    unsid -n $n -o "song_${n}.wav" song.sid
done
```

---

## Listening tips

The 6581/8580 difference is most pronounced in:
- **Filter-heavy tunes** — the 6581 filter distorts warmly; the 8580 stays
  transparent.
- **Digi-samples (4th-voice tricks)** — the 6581 passes them clearly;
  the 8580 nearly mutes them without the "digiboost" mod.
- **Combined waveforms** — slightly thinner on 8580, adding airiness to
  the right channel.

Use a pair of headphones or a stereo-imager plugin to best appreciate the
width.

---

## Crate dependency

`unsid` depends on
[`sidplayfp-sys`](https://github.com/sandlbn/sidplayfp-sys) for the Rust FFI
bindings to libsidplayfp, plus:

| Crate | Purpose |
|---|---|
| `clap 4` | CLI argument parsing |
| `hound 3` | Pure-Rust WAV writer |
| `anyhow 1` | Ergonomic error handling |

---

## License

MIT
