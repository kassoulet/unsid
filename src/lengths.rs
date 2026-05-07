use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub struct SongLengths {
    lengths: HashMap<String, Vec<u32>>, // MD5 -> [length in seconds, ...]
    paths:   HashMap<String, Vec<u32>>, // Path -> [length in seconds, ...]
}

impl SongLengths {
    pub fn load(path: &Path) -> Result<Self> {
        let file = File::open(path).context("Failed to open Songlengths.txt")?;
        let reader = BufReader::new(file);
        let mut lengths = HashMap::new();
        let mut paths = HashMap::new();

        for line in reader.lines() {
            let line = line?;
            if line.starts_with(';') || line.is_empty() || !line.contains('=') {
                continue;
            }

            // Format: <MD5>=<length1> <length2> ... ; <path>
            let parts: Vec<&str> = line.split('=').collect();
            if parts.len() < 2 {
                continue;
            }

            let md5 = parts[0].to_lowercase();
            let rest = parts[1];
            
            let mut parts_rest = rest.split(';');
            let data = parts_rest.next().unwrap_or("").trim();
            let path_part = parts_rest.next().map(|s| s.trim()).unwrap_or("");
            
            let mut song_times = Vec::new();
            for time_str in data.split_whitespace() {
                if let Some(seconds) = parse_time(time_str) {
                    song_times.push(seconds);
                }
            }
            
            if !song_times.is_empty() {
                lengths.insert(md5, song_times.clone());
                if !path_part.is_empty() {
                    paths.insert(path_part.to_lowercase(), song_times);
                }
            }
        }

        Ok(Self { lengths, paths })
    }

    pub fn get(&self, md5: &str, tune: u32) -> Option<u32> {
        let md5_lower = md5.to_lowercase();
        self.lengths.get(&md5_lower).and_then(|times| {
            let idx = (tune.saturating_sub(1)) as usize;
            times.get(idx).copied()
        })
    }

    pub fn get_by_path(&self, path: &str, tune: u32) -> Option<u32> {
        self.paths.get(&path.to_lowercase()).and_then(|times| {
            let idx = (tune.saturating_sub(1)) as usize;
            times.get(idx).copied()
        })
    }
}

fn parse_time(s: &str) -> Option<u32> {
    // Format: M:SS or H:MM:SS
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        2 => {
            let m: u32 = parts[0].parse().ok()?;
            let s: u32 = parts[1].parse().ok()?;
            Some(m * 60 + s)
        }
        3 => {
            let h: u32 = parts[0].parse().ok()?;
            let m: u32 = parts[1].parse().ok()?;
            let s: u32 = parts[2].parse().ok()?;
            Some(h * 3600 + m * 60 + s)
        }
        _ => None,
    }
}

pub fn download_db() -> Result<()> {
    println!("Songlengths.txt not found.");
    println!("Would you like to download it from HVSC? (y/n)");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    
    if input.trim().to_lowercase() == "y" {
        println!("Downloading Songlengths.txt...");
        let url = "https://www.c64.org/hvsc/Songlengths.txt";
        let mut response = reqwest::blocking::get(url)?;
        if !response.status().is_success() {
            anyhow::bail!("Failed to download: {}", response.status());
        }
        let mut file = File::create("Songlengths.txt")?;
        std::io::copy(&mut response, &mut file)?;
        println!("Download complete.");
        Ok(())
    } else {
        anyhow::bail!("Download cancelled.")
    }
}
