/// unsid — SID → faux-stereo WAV converter
///
/// ┌──────────────────────────────────────────────────────┐
/// │  Left  channel  →  MOS 6581  (warm, gritty, classic) │
/// │  Right channel  →  MOS 8580  (clean, precise, bright)│
/// └──────────────────────────────────────────────────────┘
///
/// We run two independent libsidplayfp engines from the same SID data,
/// each forced to a different chip model.  The subtle timbral differences
/// (filter distortion, waveform dc-offset, combined-waveform behaviour)
/// create an organic stereo width that simple panning cannot reproduce.
///
/// The two mono PCM streams are interleaved L/R into a standard 16-bit
/// stereo PCM WAV.

use anyhow::{bail, Context, Result};
use clap::Parser;
use hound::{SampleFormat, WavSpec, WavWriter};
use std::{ffi::CString, path::PathBuf};

mod lengths;

// Pull everything from the sys crate into scope.
use sidplayfp_sys::*;

// ── CLI ──────────────────────────────────────────────────────────────────────

#[derive(Parser, Debug)]
#[command(
    name    = "unsid",
    version = env!("CARGO_PKG_VERSION"),
    about   = "Convert a SID file to a faux-stereo WAV\n\
               Left = MOS 6581 (warm / gritty)   Right = MOS 8580 (clean / bright)"
)]
struct Args {
    /// Input .sid (or .mus) file
    input: PathBuf,

    /// Output WAV file  [default: <input>.wav]
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Sub-tune number to render (0 = use the file's default)
    #[arg(short = 'n', long, default_value = "0")]
    tune: u32,

    /// Output sample rate in Hz
    #[arg(short = 'r', long, default_value = "44100")]
    rate: u32,

    /// Maximum render duration in seconds (0 = 5-minute safety cap)
    #[arg(short, long, default_value = "0")]
    duration: u32,

    /// Samples per render chunk  (higher = fewer syscalls, more latency)
    #[arg(long, default_value = "4096")]
    chunk: usize,

    /// 6581 filter curve  0.0 (brightest/light) … 1.0 (darkest)  [default 0.5]
    #[arg(long, default_value = "0.5")]
    filter_6581: f64,

    /// 8580 filter curve  0.0 (brightest/light) … 1.0 (darkest)  [default 0.5]
    #[arg(long, default_value = "0.5")]
    filter_8580: f64,

    /// Enable 8580 Digiboost (boosts low-volume 4-bit samples)
    #[arg(long)]
    digiboost: bool,

    /// Output individual chips as separate mono WAVs
    #[arg(long)]
    stems: bool,
}

// ── Tiny helpers ─────────────────────────────────────────────────────────────

/// Borrow a C string pointer as a Rust &str (lifetime is 'static here because
/// the pointed-to strings live inside the C++ objects for their whole lifetime).
unsafe fn c_str(p: *const std::os::raw::c_char) -> &'static str {
    if p.is_null() {
        return "";
    }
    std::ffi::CStr::from_ptr(p)
        .to_str()
        .unwrap_or("<invalid utf-8>")
}

// ── Engine factory ───────────────────────────────────────────────────────────

/// All resources for one playback engine, bundled so we can drop them cleanly.
struct Engine {
    engine:  *mut SidPlayFp,
    builder: *mut ReSIDfpBuilder,
    /// We keep a copy of the config pointer because SidPlayFp does not own it.
    _config: SidConfig,
}

impl Engine {
    /// Create, configure and load one engine.
    ///
    /// # Safety
    /// `tune` must be a valid `SidTune *`; the caller must not free it while
    /// this engine is alive.
    unsafe fn new(
        tune: *mut SidTune,
        tune_num: c_uint,
        rate: u32,
        model: SidConfig_sid_model_t,
        filter_6581: f64,
        filter_8580: f64,
        digiboost: bool,
    ) -> Result<Self> {
        let label = if model == MOS6581 {
            "6581"
        } else {
            "8580"
        };

        // ── ReSIDfp builder ──────────────────────────────────────────────────
        let name = CString::new(format!("ReSIDfp-{label}")).unwrap();
        let builder = ReSIDfpBuilder_new(name.as_ptr());
        if builder.is_null() {
            bail!("ReSIDfpBuilder_new returned null ({label})");
        }

        // One SID chip per engine (we're rendering mono per engine)
        let n_created = ReSIDfpBuilder_create(builder, 1);
        if n_created == 0 || ReSIDfpBuilder_getStatus(builder) == 0 {
            let err = c_str(ReSIDfpBuilder_error(builder));
            bail!("ReSIDfpBuilder create failed ({label}): {err}");
        }

        // Fine-tune the filter shapes for the desired chip character
        ReSIDfpBuilder_filter6581Curve(builder, filter_6581);
        ReSIDfpBuilder_filter8580Curve(builder, filter_8580);

        // ── SidConfig ────────────────────────────────────────────────────────
        let mut cfg: SidConfig = std::mem::zeroed();
        cfg.frequency        = rate;
        cfg.playback         = MONO;
        cfg.defaultSidModel  = model;
        cfg.forceSidModel    = true;  // always override what the tune requests
        cfg.sidEmulation     = ReSIDfpBuilder_as_sidbuilder(builder);
        cfg.samplingMethod   = INTERPOLATE;
        cfg.fastSampling     = false;
        cfg.digiBoost        = digiboost;

        // ── sidplayfp engine ─────────────────────────────────────────────────
        let engine = SidPlayFp_new();
        if engine.is_null() {
            bail!("SidPlayFp_new returned null ({label})");
        }

        if !SidPlayFp_config(engine, &cfg) {
            let err = c_str(SidPlayFp_error(engine));
            bail!("SidPlayFp_config failed ({label}): {err}");
        }

        // Select sub-tune on the shared SidTune object
        // (both engines will call this before their respective load — that's
        //  fine because they share the same SidTune data; each engine caches
        //  what it needs on load)
        SidTune_selectSong(tune, tune_num);

        if !SidPlayFp_load(engine, tune) {
            let err = c_str(SidPlayFp_error(engine));
            bail!("SidPlayFp_load failed ({label}): {err}");
        }

        Ok(Self { engine, builder, _config: cfg })
    }

    #[inline]
    unsafe fn time_ms(&self) -> u32 {
        SidPlayFp_timeMs(self.engine)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            SidPlayFp_delete(self.engine);
            ReSIDfpBuilder_delete(self.builder);
        }
    }
}

// ── main ─────────────────────────────────────────────────────────────────────

fn main() -> Result<()> {
    let args = Args::parse();

    // ── Resolve paths ────────────────────────────────────────────────────────
    let output = args.output.unwrap_or_else(|| {
        let mut p = args.input.clone();
        p.set_extension("wav");
        p
    });

    // ── Load SID tune ────────────────────────────────────────────────────────
    let input_str = args
        .input
        .to_str()
        .context("Input path is not valid UTF-8")?;
    let input_cstr = CString::new(input_str)?;

    let tune = unsafe { SidTune_new(input_cstr.as_ptr()) };
    if tune.is_null() {
        bail!("Could not load SID file: {}", args.input.display());
    }

    // Print metadata from the SID header
    unsafe {
        let info = SidTune_getInfo(tune);
        if !info.is_null() {
            let title    = c_str(SidTuneInfo_infoString(info, 0)); // title
            let author   = c_str(SidTuneInfo_infoString(info, 1)); // author
            let released = c_str(SidTuneInfo_infoString(info, 2)); // released
            let songs    = SidTuneInfo_songs(info);
            let start    = SidTuneInfo_startSong(info);
            println!("┌─ SID Header ───────────────────────────────");
            if !title.is_empty()    { println!("│  Title    : {title}"); }
            if !author.is_empty()   { println!("│  Author   : {author}"); }
            if !released.is_empty() { println!("│  Released : {released}"); }
            println!("│  Tunes    : {songs}  (default sub-tune: {start})");
            println!("└────────────────────────────────────────────");
        }
    }

    let db_path = PathBuf::from("Songlengths.txt");
    if !db_path.exists() {
        lengths::download_db().ok();
    }
    
    let db = if db_path.exists() {
        lengths::SongLengths::load(&db_path).ok()
    } else {
        None
    };

    let md5 = unsafe {
        let p = SidTune_MD5(tune);
        if p.is_null() {
            None
        } else {
            Some(std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned())
        }
    };

    // Determine which sub-tune to play
    let tune_num: c_uint = if args.tune == 0 {
        unsafe {
            let info = SidTune_getInfo(tune);
            if info.is_null() {
                1
            } else {
                SidTuneInfo_startSong(info)
            }
        }
    } else {
        args.tune
    };

    let detected_duration = if let (Some(db), Some(md5)) = (&db, &md5) {
        db.get(md5, tune_num)
    } else {
        None
    };

    let max_ms: u64 = if args.duration > 0 {
        args.duration as u64 * 1_000
    } else if let Some(d) = detected_duration {
        d as u64 * 1_000
    } else {
        300_000 // 5-minute safety cap
    };

    let dur_label = if args.duration > 0 {
        format!("{} s (CLI)", args.duration)
    } else if let Some(d) = detected_duration {
        format!("{} s (detected)", d)
    } else {
        "300 s (safety cap)".to_string()
    };
    println!("\nRendering sub-tune #{tune_num} at {} Hz — max {dur_label}", args.rate);
    println!("  Left  →  MOS 6581  filter curve {:.2}", args.filter_6581);
    println!("  Right →  MOS 8580  filter curve {:.2} (Digiboost: {})\n", args.filter_8580, if args.digiboost { "on" } else { "off" });

    // ── Build both engines ───────────────────────────────────────────────────
    let eng_left = unsafe {
        Engine::new(
            tune,
            tune_num,
            args.rate,
            MOS6581,
            args.filter_6581,
            args.filter_8580,
            args.digiboost,
        )
        .context("Failed to initialise MOS 6581 engine")?
    };

    let eng_right = unsafe {
        Engine::new(
            tune,
            tune_num,
            args.rate,
            MOS8580,
            args.filter_6581,
            args.filter_8580,
            args.digiboost,
        )
        .context("Failed to initialise MOS 8580 engine")?
    };

    // ── WAV writer(s) ───────────────────────────────────────────────────────
    let spec = WavSpec {
        channels:        1,
        sample_rate:     args.rate,
        bits_per_sample: 16,
        sample_format:   SampleFormat::Int,
    };

    let mut wavs = Vec::new();
    if !args.stems {
        let stereo_spec = WavSpec { channels: 2, ..spec };
        wavs.push(WavWriter::create(&output, stereo_spec)?);
    } else {
        for chip in ["6581", "8580"] {
            for voice in 0..4 { // 0-2 = voices, 3 = samples
                let mut p = output.clone();
                p.set_file_name(format!("{}_{}_{}.wav", output.file_stem().unwrap().to_string_lossy(), chip, voice));
                wavs.push(WavWriter::create(&p, spec)?);
            }
        }
    }
    
    // We need 2 engines for stereo, and 2 engines for stems (one for each model)
    // Actually, stems mode needs to isolate voices.
    // We can run the same tune through two engines and mute voices.
    
    // ── Render loop ──────────────────────────────────────────────────────────
    let chunk          = args.chunk;
    // We need buffers for 6 channels in stems mode, 2 in stereo.
    let mut buffers    = vec![vec![0i16; chunk]; if args.stems { 6 } else { 2 }];
    
    let samples_max    = max_ms * args.rate as u64 / 1_000;
    let mut total      = 0u64;

    // Report progress every 5 s of rendered audio
    let progress_step  = args.rate as u64 * 5;
    let mut next_prog  = progress_step;

    loop {
        if total >= samples_max {
            break;
        }

        let want = chunk.min((samples_max - total) as usize);

        if args.stems {
            let engines = [&eng_left, &eng_right];
            for (c_idx, engine) in engines.iter().enumerate() {
                for v_idx in 0..3 {
                    // Mute all, unmute current voice (0, 1, 2)
                    for m in 0..3 {
                        unsafe { SidPlayFp_mute(engine.engine, 0, m, m == v_idx); }
                    }
                    let buf_idx = c_idx as usize * 3 + v_idx as usize;
                    unsafe { SidPlayFp_play(engine.engine, buffers[buf_idx].as_mut_ptr(), want as u32); }
                }
            }
            for i in 0..want {
                for c in 0..6 {
                    wavs[c].write_sample(buffers[c][i])?;
                }
            }
            total += want as u64;
        } else {
            let got_l = unsafe { SidPlayFp_play(eng_left.engine, buffers[0].as_mut_ptr(), want as u32) } as usize;
            let got_r = unsafe { SidPlayFp_play(eng_right.engine, buffers[1].as_mut_ptr(), want as u32) } as usize;
            let got = got_l.min(got_r);
            if got == 0 { break; }
            for i in 0..got {
                wavs[0].write_sample(buffers[0][i])?;
                wavs[0].write_sample(buffers[1][i])?;
            }
            total += got as u64;
        }

        if total >= next_prog {
            let pos_ms = unsafe { eng_left.time_ms() };
            eprint!(
                "\r  Rendered {:.1} s  (engine pos: {:.1} s) …    ",
                total as f64 / args.rate as f64,
                pos_ms as f64 / 1_000.0
            );
            next_prog += progress_step;
        }
    }

    // ── Finalise ─────────────────────────────────────────────────────────────
    eprintln!(); // clear progress line
    for w in wavs {
        w.finalize()?;
    }

    unsafe { SidTune_delete(tune) };

    let dur_s     = total as f64 / args.rate as f64;
    if args.stems {
        println!(
            "✓  {}_6581.wav and {}_8580.wav  ({:.1} s · {} samples)",
            output.file_stem().unwrap().to_string_lossy(),
            output.file_stem().unwrap().to_string_lossy(),
            dur_s,
            total
        );
    } else {
        let file_size = std::fs::metadata(&output)
            .map(|m| m.len())
            .unwrap_or(0);

        println!(
            "✓  {}  ({:.1} s · {} samples · {:.1} MiB)",
            output.display(),
            dur_s,
            total * 2, // stereo = 2× mono samples
            file_size as f64 / 1_048_576.0
        );
    }

    Ok(())
}
