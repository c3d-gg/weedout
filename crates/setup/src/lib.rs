use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const BIREFNET_LICENSE: &str = include_str!("../BiRefNet-LICENSE.txt");

pub struct Model {
    pub license: Option<&'static str>,
    pub size: u64,
    pub sha256: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Missing,
    Invalid,
    Verified,
    Unreadable,
}

impl Model {
    pub fn status(&self, path: &Path) -> Status {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Status::Missing,
            Err(_) => return Status::Unreadable,
        };
        let mut hash = Sha256::new();
        let mut reader = file.take(self.size + 1);
        let mut buf = [0; 65536];
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => hash.update(&buf[..n]),
                Err(_) => return Status::Unreadable,
            }
        }
        if reader.limit() == 1
            && hash
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
                == self.sha256
        {
            Status::Verified
        } else {
            Status::Invalid
        }
    }
}

use tempfile::NamedTempFile;

pub struct Download<'a> {
    model: &'a Model,
    path: &'a Path,
    temp: NamedTempFile,
    received: u64,
}

impl Model {
    pub fn begin<'a>(&'a self, path: &'a Path) -> io::Result<Download<'a>> {
        let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        std::fs::create_dir_all(dir)?;
        let temp = tempfile::Builder::new()
            .prefix(".weedout-model-v1-")
            .rand_bytes(24)
            .suffix(".part")
            .tempfile_in(dir)?;
        // Windows cleanup requires exclusive access. Unix writers take an advisory lock.
        #[cfg(unix)]
        temp.as_file().try_lock()?;
        Ok(Download {
            model: self,
            path,
            temp,
            received: 0,
        })
    }
}

impl Download<'_> {
    pub fn append(&mut self, chunk: &[u8]) -> io::Result<u64> {
        self.received += chunk.len() as u64;
        if self.received > self.model.size {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.temp.write_all(chunk)?;
        Ok(self.received)
    }

    pub fn finish(self) -> io::Result<()> {
        if self.model.status(self.temp.path()) != Status::Verified {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // Publish the notice first so an I/O failure cannot install unaccompanied weights.
        if let Some(license) = self.model.license {
            let mut notice =
                NamedTempFile::new_in(self.path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
            notice.write_all(license.as_bytes())?;
            notice.persist(self.path.with_added_extension("LICENSE.txt"))?;
        }
        self.temp.persist(self.path)?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmenterId {
    Lite,
    General,
    Portrait,
}

struct Descriptor {
    label: &'static str,
    filename: &'static str,
    release: (Model, &'static str),
}
impl SegmenterId {
    fn descriptor(self) -> Descriptor {
        match self {
            Self::Lite => Descriptor {
                label: "BiRefNet General Lite",
                filename: "birefnet-general-lite.onnx",
                release: (LITE, SOURCE),
            },
            Self::General => Descriptor {
                label: "BiRefNet General",
                filename: "birefnet-general.onnx",
                release: (
                    Model {
                        license: Some(BIREFNET_LICENSE),
                        size: 972_666_916,
                        sha256: "58f621f00f5d756097615970a88a791584600dcf7c45b18a0a6267535a1ebd3c",
                    },
                    "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-epoch_244.onnx",
                ),
            },
            Self::Portrait => Descriptor {
                label: "BiRefNet Portrait",
                filename: "birefnet-portrait.onnx",
                release: (
                    Model {
                        license: Some(BIREFNET_LICENSE),
                        size: 972_666_916,
                        sha256: "1ba1c8ff5a7bbfadc8d8d13fb11d7be793f91f23d9d466549e37a854f6668f99",
                    },
                    "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-portrait-epoch_150.onnx",
                ),
            },
        }
    }
    pub fn label(self) -> &'static str {
        self.descriptor().label
    }
    pub fn filename(self) -> &'static str {
        self.descriptor().filename
    }
    pub fn release(self) -> (Model, &'static str) {
        self.descriptor().release
    }
}

#[derive(Clone)]
pub struct SegmenterPaths {
    pub lite: PathBuf,
    pub general: PathBuf,
    pub portrait: PathBuf,
}

impl SegmenterPaths {
    pub fn path(&self, id: SegmenterId) -> &Path {
        match id {
            SegmenterId::Lite => &self.lite,
            SegmenterId::General => &self.general,
            SegmenterId::Portrait => &self.portrait,
        }
    }
}

pub struct ModelPaths {
    pub segmenters: SegmenterPaths,
    pub matte: PathBuf,
}

impl ModelPaths {
    pub fn new(root: &Path, lite: Option<PathBuf>) -> Self {
        Self {
            matte: root.join("vitmatte.onnx"),
            segmenters: SegmenterPaths {
                lite: lite.unwrap_or_else(|| root.join(SegmenterId::Lite.filename())),
                general: root.join(SegmenterId::General.filename()),
                portrait: root.join(SegmenterId::Portrait.filename()),
            },
        }
    }

    pub fn path(&self, asset: Asset) -> &Path {
        match asset {
            Asset::Matte => &self.matte,
            Asset::Segmenter(id) => self.segmenters.path(id),
        }
    }
}

pub const LITE: Model = Model {
    license: Some(BIREFNET_LICENSE),
    size: 224_005_088,
    sha256: "5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333",
};
pub const SOURCE: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx";

pub const MATTE: Model = Model {
    license: None,
    size: 114_423_212,
    sha256: "d232841ac9d9657df3e62f6c92ed425ee25df18d337245cd8b903fc1ba183631",
};
pub const MATTE_SOURCE: &str = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/vitmatte-small-distinctions-646.onnx";

#[derive(Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Asset {
    Matte,
    #[serde(untagged)]
    Segmenter(SegmenterId),
}

impl Asset {
    pub fn release(self) -> (Model, &'static str) {
        match self {
            Self::Matte => (MATTE, MATTE_SOURCE),
            Self::Segmenter(id) => id.release(),
        }
    }
}

pub async fn acquire(
    path: &Path,
    cancelled: tokio::sync::mpsc::Receiver<()>,
    progress: impl FnMut(u64),
) -> Result<(), &'static str> {
    download(
        Asset::Segmenter(SegmenterId::Lite),
        path,
        cancelled,
        progress,
    )
    .await
}

pub async fn download(
    asset: Asset,
    path: &Path,
    mut cancelled: tokio::sync::mpsc::Receiver<()>,
    mut progress: impl FnMut(u64),
) -> Result<(), &'static str> {
    const NETWORK: &str = "Download interrupted. Check your connection and retry.";
    const STORAGE: &str = "Cannot save the model. Check free space and folder permissions.";
    const INVALID: &str = "Size or SHA-256 verification failed. Retry the download.";
    let Asset::Segmenter(id) = asset else {
        return Err("ViTMatte downloads are unavailable while conversion rights are under review.");
    };
    let (model, source) = id.release();
    let transfer = async {
        let mut download = model.begin(path).map_err(|_| STORAGE)?;
        let client = reqwest::Client::builder()
            .https_only(true)
            .read_timeout(std::time::Duration::from_secs(45))
            .build()
            .map_err(|_| NETWORK)?;
        let mut response = client
            .get(source)
            .send()
            .await
            .map_err(|_| NETWORK)?
            .error_for_status()
            .map_err(|_| NETWORK)?;
        if response
            .content_length()
            .is_some_and(|size| size != model.size)
        {
            return Err(INVALID);
        }
        let mut last = 0;
        while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
            let bytes = download.append(&chunk).map_err(|e| {
                if e.kind() == io::ErrorKind::InvalidData {
                    INVALID
                } else {
                    STORAGE
                }
            })?;
            if bytes == model.size || bytes - last >= 1024 * 1024 {
                progress(bytes);
                last = bytes;
            }
        }
        download.finish().map_err(|e| {
            if e.kind() == io::ErrorKind::InvalidData {
                INVALID
            } else {
                STORAGE
            }
        })
    };
    tokio::select! {
        biased;
        _ = cancelled.recv() => Err("Download cancelled."),
        result = transfer => result,
    }
}

/// Advisory only. Eligibility says nothing about the provider used by a session.
pub fn recommend(
    cpu_only: bool,
    eligible: bool,
    threads: usize,
    memory_gib: Option<u64>,
) -> SegmenterId {
    if memory_gib >= Some(16) && ((!cpu_only && eligible) || threads >= 8) {
        SegmenterId::General
    } else {
        SegmenterId::Lite
    }
}

#[derive(serde::Serialize)]
pub struct CatalogEntry {
    pub id: Asset,
    pub label: &'static str,
    pub purpose: &'static str,
    pub refinement: bool,
    pub notice: &'static str,
    pub references: &'static [&'static str],
}

pub fn catalog() -> Vec<CatalogEntry> {
    use SegmenterId::{General, Lite, Portrait};
    let segmenter = |id: SegmenterId, purpose, references| CatalogEntry {
        id: Asset::Segmenter(id),
        label: id.label(),
        purpose,
        refinement: false,
        notice: "ZhengPeng’s BiRefNet v1 ONNX export, hosted by rembg on GitHub. MIT covers the weights. Keep the accompanying notice with copies. Review training data terms separately before commercial use.",
        references,
    };
    vec![
        segmenter(
            Lite,
            "Remove backgrounds with a smaller download and lower memory use.",
            &[
                "BiRefNet v1",
                "MIT for weights",
                "MIT notice",
                "rembg release",
                "rembg upload",
                "DIS5K terms",
            ][..],
        ),
        segmenter(
            General,
            "Remove backgrounds in varied scenes with the full-size model.",
            &[
                "BiRefNet v1",
                "MIT for weights",
                "MIT notice",
                "rembg release",
                "DIS5K terms",
            ],
        ),
        segmenter(
            Portrait,
            "People and headshots. Remove the background from portrait photos.",
            &[
                "BiRefNet v1",
                "MIT for weights",
                "MIT notice",
                "rembg release",
                "P3M terms",
                "humans dataset",
            ],
        ),
        CatalogEntry {
            id: Asset::Matte,
            label: "ViTMatte",
            purpose: "Refines the edges of an existing mask. It cannot remove a background by itself.",
            refinement: true,
            notice: "Hust Vision Lab’s ViTMatte code is MIT. The checkpoint card lists Apache-2.0. Daniel Gatis documents the fixed 1024 × 1024 rembg export on GitHub. Its exact input revision and conversion rights remain unresolved. Review Distinctions-646 dataset access separately.",
            references: &[
                "ViTMatte code",
                "ViTMatte export",
                "checkpoint card",
                "Distinctions-646",
            ],
        },
    ]
}
