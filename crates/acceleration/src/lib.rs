use serde::Deserialize;
use std::{collections::BTreeMap, io, path::Path, sync::LazyLock};

/// First GPU reported by the driver. Require Turing or newer and a CUDA 12.9 driver.
pub fn supported(report: &str) -> bool {
    let Some((gpu, driver)) = report.lines().next().and_then(|line| line.split_once(',')) else {
        return false;
    };
    matches!(gpu.trim().parse::<f32>(), Ok(cap) if (7.5..=12.1).contains(&cap))
        && matches!(driver.trim().parse::<f32>(), Ok(version) if version >= 576.02)
}

#[derive(Deserialize)]
struct Digest {
    size: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct Package {
    files: BTreeMap<String, Digest>,
}

// Pin the extracted files too. Never trust local receipts or extract an archive path.
static PACKAGES: LazyLock<Vec<Package>> =
    LazyLock::new(|| serde_json::from_str(include_str!("cuda.json")).unwrap());

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum State {
    Missing,
    Damaged,
    Verified,
}

pub fn inspect(dir: &Path) -> State {
    if !PACKAGES
        .iter()
        .flat_map(|p| p.files.keys())
        .any(|name| dir.join(name).exists())
    {
        return State::Missing;
    }
    for package in PACKAGES.iter() {
        for (name, file) in &package.files {
            if verify(&dir.join(name), file.size, &file.sha256).is_err() {
                return State::Damaged;
            }
        }
    }
    State::Verified
}

/// Only the pinned extracted filenames belong to this installation.
pub fn filenames() -> impl Iterator<Item = &'static str> {
    PACKAGES
        .iter()
        .flat_map(|p| p.files.keys().map(String::as_str))
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub enum NvidiaStatus {
    Unavailable,
    Verified,
}

impl State {
    pub fn status(self) -> NvidiaStatus {
        match self {
            Self::Missing | Self::Damaged => NvidiaStatus::Unavailable,
            Self::Verified => NvidiaStatus::Verified,
        }
    }
}

use sha2::{Digest as _, Sha256};
use std::fs::File;
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn verify(path: &Path, size: u64, sha256: &str) -> io::Result<()> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    use io::Read;
    if file.metadata()?.len() == size {
        let mut buf = vec![0; 256 * 1024];
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        if hex(&hash.finalize()) == sha256 {
            return Ok(());
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "Size or SHA-256 check failed",
    ))
}
