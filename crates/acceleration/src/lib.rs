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
    url: String,
    #[serde(flatten)]
    archive: Digest,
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

pub fn size() -> u64 {
    PACKAGES.iter().map(|p| p.archive.size).sum()
}

/// Only the pinned extracted filenames belong to this installation.
pub fn filenames() -> impl Iterator<Item = &'static str> {
    PACKAGES
        .iter()
        .flat_map(|p| p.files.keys().map(String::as_str))
}

pub fn install<R: io::Read>(
    dir: &Path,
    accepted_terms: bool,
    mut open: impl FnMut(&str) -> io::Result<R>,
    mut progress: impl FnMut(u64) -> bool,
) -> io::Result<()> {
    if !accepted_terms {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Review and accept the CUDA and cuDNN agreements before setup.",
        ));
    }
    let mut done = 0;
    for package in PACKAGES.iter() {
        let mut missing = Vec::new();
        for (name, file) in &package.files {
            if !progress(done) {
                return Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "Download cancelled",
                ));
            }
            if verify(&dir.join(name), file.size, &file.sha256).is_err() {
                missing.push((name, file));
            }
        }
        let archive = &package.archive;
        if !missing.is_empty() {
            let wheel = stage(
                dir,
                open(&package.url)?,
                archive.size,
                &archive.sha256,
                |n| progress(done + n),
            )?;
            let mut zip = zip::ZipArchive::new(wheel.reopen()?)?;
            for (name, file) in missing {
                let index = zip
                    .file_names()
                    .position(|path| {
                        let base = path.rsplit('/').next().unwrap();
                        name == base
                            || (name.ends_with(&format!("-{base}")) && !name.ends_with(".dll"))
                    })
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidData, format!("Missing {name}"))
                    })?;
                let staged = stage(dir, zip.by_index(index)?, file.size, &file.sha256, |_| {
                    progress(done + archive.size)
                })?;
                staged.persist(dir.join(name)).map_err(|e| {
                    io::Error::new(e.error.kind(), format!(
                        "Cannot replace {name}. Save edits, close all Weedout windows and retry repair before opening a photo."
                    ))
                })?;
            }
        }
        done += archive.size;
    }
    // An intact final archive has no transfer callback to report completion.
    progress(done);
    Ok(())
}

impl State {
    pub fn action(self) -> &'static str {
        match self {
            Self::Missing => "Install",
            Self::Damaged => "Repair",
            Self::Verified => "Verify",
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

fn stage(
    dir: &Path,
    mut source: impl io::Read,
    size: u64,
    sha256: &str,
    mut progress: impl FnMut(u64) -> bool,
) -> io::Result<tempfile::NamedTempFile> {
    use io::Write;
    std::fs::create_dir_all(dir)?;
    let mut stage = tempfile::Builder::new()
        .prefix(".weedout-cuda-v1-")
        .rand_bytes(24)
        .suffix(".part")
        .tempfile_in(dir)?;
    #[cfg(unix)]
    stage.as_file().try_lock()?;
    let mut buf = vec![0; 128 * 1024];
    let mut total = 0;
    let cancelled = || io::Error::new(io::ErrorKind::Interrupted, "Download cancelled");
    loop {
        if !progress(total) {
            return Err(cancelled());
        }
        let n = source.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Download exceeds expected size",
            ));
        }
        stage.write_all(&buf[..n])?;
    }
    stage.as_file().sync_all()?;
    verify(stage.path(), size, sha256)?;
    if !progress(total) {
        return Err(cancelled());
    }
    Ok(stage)
}
