use std::path::Path;
use std::process::Command;

#[test]
fn test_sid_to_stereo() {
    let output_wav = "tests/output/test_output.wav";

    let status = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("tests/sids/Andropolis.sid")
        .arg("-o")
        .arg(output_wav)
        .arg("--duration")
        .arg("5") // Render 5 seconds
        .status()
        .expect("Failed to run unsid");

    assert!(status.success());
    assert!(Path::new(output_wav).exists());
}

#[test]
fn test_sid_to_stems() {
    let output_prefix = "test_stem";
    let output_path = format!("tests/output/{}.wav", output_prefix);

    let status = Command::new("cargo")
        .arg("run")
        .arg("--")
        .arg("tests/sids/Andropolis.sid")
        .arg("-o")
        .arg(&output_path)
        .arg("--duration")
        .arg("5")
        .arg("--stems")
        .status()
        .expect("Failed to run unsid");

    assert!(status.success());

    for chip in &["6581", "8580"] {
        for voice in 0..3 {
            let p = format!("tests/output/{}_{}_{}.wav", output_prefix, chip, voice);
            assert!(Path::new(&p).exists(), "File {} should exist", p);
        }
    }
}
