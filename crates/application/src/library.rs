use super::{Device, FallbackCause, SegmenterId, Session};
use image::{DynamicImage, GrayImage, RgbImage};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};
use uuid::Uuid;
use weedout_editing::{Document, Edits};

#[derive(Clone)]
pub struct Library(PathBuf, Option<String>);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Location {
    weedout_library_v1: Destination,
}

#[derive(Serialize, Deserialize)]
enum Destination {
    Default,
    Folder(PathBuf, String),
}

const LOCATION: &str = "weedout-location.json";
const MARKER: &str = ".weedout-library-v1";
const FOLDER: &str = "Weedout Library";

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub revision: u64,
    #[serde(default)]
    pub imported_us: u64,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Header {
    entry: Entry,
    width: u32,
    height: u32,
    edits: Option<Edits>,
    has_matte: bool,
    source_alpha: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<Origin>,
}

#[derive(Serialize, Deserialize)]
struct Origin {
    model: SegmenterId,
    device: SavedDevice,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cause: Option<FallbackCause>,
}

// Only completed inference belongs in a project. Never persist runtime diagnostics.
#[derive(Serialize, Deserialize)]
enum SavedDevice {
    Cpu,
    Cuda,
    CpuFallback,
}

impl Origin {
    fn capture(session: &Session) -> Option<Self> {
        Some(Self {
            model: session.last_model()?,
            cause: match session.last_device()? {
                Device::CpuFallback(reason) if reason != FallbackCause::Unknown => Some(reason),
                _ => None,
            },
            device: match session.last_device()? {
                Device::Cpu => SavedDevice::Cpu,
                Device::Cuda => SavedDevice::Cuda,
                Device::CpuFallback(_) => SavedDevice::CpuFallback,
                Device::TryingCuda => return None,
            },
        })
    }

    fn restore(self) -> (SegmenterId, Device) {
        let device = match self.device {
            SavedDevice::Cpu => Device::Cpu,
            SavedDevice::Cuda => Device::Cuda,
            SavedDevice::CpuFallback => {
                Device::CpuFallback(self.cause.unwrap_or(FallbackCause::Unknown))
            }
        };
        (self.model, device)
    }
}

pub(super) struct Storage {
    path: PathBuf,
    library: Library,
    entry: Entry,
    failure: Option<&'static str>,
    writing: std::sync::Weak<()>,
    pub(super) saved: Option<u64>,
}

fn invalid() -> io::Error {
    io::Error::other("Invalid Weedout project.")
}

const MAGIC: &[u8; 8] = b"WEEDOUT1";
const MAX_HEADER: usize = 32 * 1024 * 1024;

fn read_header(file: &mut File, id: &str) -> io::Result<Header> {
    let mut magic = [0; 8];
    file.read_exact(&mut magic)?;
    let mut len = [0; 4];
    file.read_exact(&mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if &magic != MAGIC || len > MAX_HEADER {
        return Err(invalid());
    }
    let mut bytes = vec![0; len];
    file.read_exact(&mut bytes)?;
    let header: Header = serde_json::from_slice(&bytes)?;
    let n = u64::from(header.width) * u64::from(header.height);
    if header.entry.id != id || n == 0 || n > 256 * 1024 * 1024 || header.entry.revision == u64::MAX
    {
        return Err(invalid());
    }
    let channels = match (header.edits.is_some(), header.has_matte) {
        (true, true) => 5,
        (true, false) => 4,
        (false, false) => 3,
        _ => return Err(invalid()),
    };
    if file.metadata()?.len() != 12 + len as u64 + n * (channels + u64::from(header.source_alpha)) {
        return Err(invalid());
    }
    Ok(header)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Labels {
    weedout_project: String,
    favorite: bool,
    tags: Vec<String>,
}

fn read_optional<T: serde::de::DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
        Ok(m) if !m.is_file() || m.len() > 65536 => Err(invalid()),
        Ok(_) => Ok(Some(serde_json::from_reader(File::open(path)?)?)),
    }
}

fn publish(path: &Path, data: &impl Serialize, replace: bool) -> io::Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or_else(invalid)?)?;
    serde_json::to_writer(&mut file, data)?;
    file.as_file().sync_all()?;
    if replace {
        file.persist(path).map_err(|e| e.error)?;
    } else {
        file.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(())
}

impl Library {
    pub fn directory(&self) -> &Path {
        &self.0
    }

    fn verify(&self) -> io::Result<()> {
        if let Some(expected) = &self.1 {
            if !self.0.symlink_metadata()?.is_dir()
                || read_optional::<String>(&self.0.join(MARKER))?.as_ref() != Some(expected)
            {
                return Err(invalid());
            }
        }
        Ok(())
    }

    fn location(&self) -> io::Result<Option<Location>> {
        let location: Option<Location> = read_optional(&self.0.join(LOCATION))?;
        if let Some(Destination::Folder(path, id)) =
            location.as_ref().map(|l| &l.weedout_library_v1)
            && (!path.is_absolute() || !path.ends_with(FOLDER) || Uuid::parse_str(id).is_err())
        {
            return Err(invalid());
        }
        Ok(location)
    }

    pub fn selected(&self) -> io::Result<Self> {
        Ok(match self.location()?.map(|l| l.weedout_library_v1) {
            Some(Destination::Folder(path, id)) => Self(path, Some(id)),
            _ => self.clone(),
        })
    }

    /// Switch future imports only. In-flight saves keep their original directory and identity.
    pub fn choose(&self, parent: Option<&Path>) -> io::Result<()> {
        let replace = self.location()?.is_some();
        let weedout_library_v1 = if let Some(parent) = parent {
            if !parent.is_absolute() || !parent.is_dir() {
                return Err(invalid());
            }
            let path = parent.join(FOLDER);
            let marker = path.join(MARKER);
            match fs::create_dir(&path) {
                Ok(()) => publish(&marker, &Uuid::new_v4().to_string(), false)?,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e),
            }
            if !path.symlink_metadata()?.is_dir() {
                return Err(invalid());
            }
            let id: String = read_optional(&marker)?.ok_or_else(invalid)?;
            Uuid::parse_str(&id).map_err(|_| invalid())?;
            tempfile::NamedTempFile::new_in(&path)?;
            Destination::Folder(path, id)
        } else {
            Destination::Default
        };
        publish(
            &self.0.join(LOCATION),
            &Location { weedout_library_v1 },
            replace,
        )
    }

    fn labels(&self, id: &str) -> io::Result<Option<Labels>> {
        let labels: Option<Labels> = read_optional(&self.0.join(format!("{id}.labels")))?;
        if labels.as_ref().is_some_and(|l| l.weedout_project != id) {
            return Err(invalid());
        }
        Ok(labels)
    }

    pub fn organize(&self, id: &str, favorite: bool, input: Vec<String>) -> io::Result<()> {
        self.verify()?;
        let key = Uuid::parse_str(id).map_err(|_| invalid())?;
        let project = self.0.join(format!("{key}.weedout"));
        if !project.symlink_metadata()?.is_file() {
            return Err(invalid());
        }
        read_header(&mut File::open(project)?, id)?;
        let mut tags: Vec<String> = Vec::new();
        for tag in input {
            let tag = tag.trim();
            if tag.is_empty() || tags.iter().any(|t| t.to_lowercase() == tag.to_lowercase()) {
                continue;
            }
            if tags.len() >= 32
                || tag.chars().count() > 48
                || tag.contains(',')
                || tag.contains(char::is_control)
            {
                return Err(invalid());
            }
            tags.push(tag.to_owned());
        }
        publish(
            &self.0.join(format!("{id}.labels")),
            &Labels {
                weedout_project: id.into(),
                favorite,
                tags,
            },
            self.labels(id)?.is_some(),
        )
    }

    /// Use an existing, dedicated Weedout directory. Never recreate a disconnected volume.
    pub fn new(directory: impl AsRef<Path>) -> Self {
        Self(directory.as_ref().to_owned(), None)
    }

    pub fn import(&self, name: &str, photo: impl Into<DynamicImage>) -> Option<Session> {
        let mut session = Session::open_image(photo.into())?;
        self.attach(&mut session, name).then_some(session)
    }

    /// Start retaining this session without replacing its document or undo history.
    pub fn attach(&self, session: &mut Session, name: &str) -> bool {
        if session.storage.is_some()
            || session.preview.is_some()
            || session.processing_current()
            || session.exporting.upgrade().is_some()
        {
            return false;
        }
        let id = Uuid::new_v4().to_string();
        session.storage = Some(Storage {
            library: self.clone(),
            path: self.0.join(format!("{id}.weedout")),
            entry: Entry {
                id,
                name: name.into(),
                revision: 0,
                favorite: false,
                tags: Vec::new(),
                imported_us: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_micros() as u64,
            },
            failure: None,
            writing: Default::default(),
            saved: None,
        });
        true
    }

    pub fn entries(&self) -> io::Result<Vec<Entry>> {
        self.verify()?;
        let mut entries = Vec::new();
        for item in fs::read_dir(&self.0)? {
            let item = item?;
            let path = item.path();
            if !item.file_type().is_ok_and(|kind| kind.is_file())
                || path.extension() != Some("weedout".as_ref())
            {
                continue;
            }
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if Uuid::parse_str(id).is_err() {
                continue;
            }
            let Ok(mut file) = File::open(&path) else {
                continue;
            };
            if let Ok(header) = read_header(&mut file, id) {
                let mut entry = header.entry;
                // A damaged or unrelated label file must not hide an editable photo.
                // organize() still requires a valid sidecar before replacing it.
                if let Ok(Some(labels)) = self.labels(id) {
                    entry.favorite = labels.favorite;
                    entry.tags = labels.tags;
                }
                entries.push((file.metadata()?.modified()?, entry));
            }
        }
        entries.sort_by_key(|(saved, entry)| std::cmp::Reverse((*saved, entry.imported_us)));
        Ok(entries.into_iter().map(|(_, entry)| entry).collect())
    }

    /// Return whether the active document became private. Keep the saved edit
    /// intact on failure, including when another writer has a pending save.
    pub fn remove(&self, id: &str, active: Option<&mut Session>) -> io::Result<bool> {
        self.verify()?;
        let key = Uuid::parse_str(id).map_err(|_| invalid())?;
        let path = self.0.join(format!("{key}.weedout"));
        let current = active.filter(|s| s.storage.as_ref().is_some_and(|st| st.path == path));
        if current
            .as_ref()
            .is_some_and(|s| s.close_decision() != super::CloseDecision::Safe)
        {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        // A stale Library item must not create a new lock file. Recheck under lock.
        if !path.symlink_metadata()?.is_file() {
            return Err(invalid());
        }
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("weedout.lock"))?;
        lock.lock()?;
        self.verify()?;
        if !path.symlink_metadata()?.is_file() {
            return Err(invalid());
        }
        let header = read_header(&mut File::open(&path)?, id)?;
        if current
            .as_ref()
            .is_some_and(|s| s.revision() != header.entry.revision)
        {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        let labels = self.labels(id).is_ok_and(|labels| labels.is_some());
        fs::remove_file(&path)?;
        // After the project is gone, an orphaned sidecar cannot restore it.
        if labels {
            let _ = fs::remove_file(path.with_extension("labels"));
        }
        if let Some(session) = current {
            session.storage = None;
            return Ok(true);
        }
        Ok(false)
    }

    /// Sample the planar source directly. Never load a full document for a gallery tile.
    pub fn thumbnail(&self, id: &str) -> io::Result<Vec<u8>> {
        self.verify()?;
        let key = Uuid::parse_str(id).map_err(|_| invalid())?;
        let path = self.0.join(format!("{key}.weedout"));
        if !path.symlink_metadata()?.is_file() {
            return Err(invalid());
        }
        let mut file = File::open(path)?;
        let header = read_header(&mut file, id)?;
        let (w, h) = (u64::from(header.width), u64::from(header.height));
        let longest = w.max(h).max(320);
        let (tw, th) = ((w * 320 / longest).max(1), (h * 320 / longest).max(1));
        let mut pixels = image::RgbaImage::from_pixel(tw as u32, th as u32, image::Rgba([255; 4]));
        let mut source = io::BufReader::new(file);
        for (channels, offset) in [(3, 0), (1, 3)] {
            if offset == 3 && !header.source_alpha {
                break;
            }
            let mut position = 0;
            for (x, y, pixel) in pixels.enumerate_pixels_mut() {
                let sx = (2 * u64::from(x) + 1) * w / (2 * tw);
                let sy = (2 * u64::from(y) + 1) * h / (2 * th);
                let start = (sy * w + sx) * channels;
                source.seek_relative((start - position) as i64)?;
                source.read_exact(&mut pixel.0[offset..offset + channels as usize])?;
                position = start + channels;
            }
            source.seek_relative((w * h * channels - position) as i64)?;
        }
        let mut png = io::Cursor::new(Vec::new());
        pixels
            .write_to(&mut png, image::ImageFormat::Png)
            .map_err(io::Error::other)?;
        Ok(png.into_inner())
    }

    pub fn reopen(&self, id: &str) -> io::Result<Session> {
        self.verify()?;
        let key = Uuid::parse_str(id).map_err(|_| invalid())?;
        let path = self.0.join(format!("{key}.weedout"));
        if !path.symlink_metadata()?.is_file() {
            return Err(invalid());
        }
        let mut file = File::open(&path)?;
        let Header {
            entry,
            width,
            height,
            edits,
            has_matte,
            source_alpha,
            origin,
        } = read_header(&mut file, id)?;
        let n = u64::from(width) * u64::from(height);
        let mut rgb = vec![0; n as usize * 3];
        file.read_exact(&mut rgb)?;
        let mut session =
            Session::open(RgbImage::from_raw(width, height, rgb).ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
        session.alpha = if source_alpha {
            let mut alpha = GrayImage::new(width, height);
            file.read_exact(&mut alpha)?;
            Some(Arc::new(alpha))
        } else {
            None
        };
        if let Some(edits) = edits {
            let mut mask = vec![0; n as usize];
            file.read_exact(&mut mask)?;
            let edits = if has_matte {
                let mut matte = vec![0; n as usize];
                file.read_exact(&mut matte)?;
                edits.with_matte(matte)
            } else {
                edits
            };
            session.document = Some(
                Document::reopen(width, height, mask, edits)
                    .ok_or_else(invalid)?
                    .with_source_alpha(session.alpha.clone())
                    .ok_or_else(invalid)?,
            );
            session.origins.push(origin.map(Origin::restore));
        }
        session.revision = entry.revision;
        session.storage = Some(Storage {
            library: self.clone(),
            path,
            failure: None,
            writing: Default::default(),
            saved: Some(entry.revision),
            entry,
        });
        Ok(session)
    }
}

#[must_use]
pub struct Save {
    ticket: Arc<()>,
    path: PathBuf,
    library: Library,
    header: Header,
    photo: Arc<RgbImage>,
    alpha: Option<Arc<GrayImage>>,
    mask: Option<Vec<u8>>,
    matte: Option<Vec<u8>>,
    previous: Option<u64>,
}

#[must_use]
pub struct SaveCompletion {
    ticket: Arc<()>,
    entry: Entry,
    result: io::Result<()>,
}

impl Save {
    pub fn write(self) -> SaveCompletion {
        let result = self.persist();
        SaveCompletion {
            ticket: self.ticket,
            entry: self.header.entry,
            result,
        }
    }

    fn persist(&self) -> io::Result<()> {
        self.library.verify()?;
        let bytes = serde_json::to_vec(&self.header)?;
        if bytes.len() > MAX_HEADER {
            return Err(invalid());
        }
        let mut file = tempfile::NamedTempFile::new_in(self.path.parent().ok_or_else(invalid)?)?;
        file.write_all(MAGIC)?;
        file.write_all(&(bytes.len() as u32).to_le_bytes())?;
        file.write_all(&bytes)?;
        file.write_all(&self.photo)?;
        if let Some(alpha) = &self.alpha {
            file.write_all(alpha)?
        }
        if let Some(mask) = &self.mask {
            file.write_all(mask)?
        }
        if let Some(matte) = &self.matte {
            file.write_all(matte)?
        }
        file.as_file().sync_all()?;
        // Lock a stable sibling. Replacing the project changes its file identity.
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path.with_extension("weedout.lock"))?;
        lock.lock()?;
        self.library.verify()?;
        if let Some(previous) = self.previous {
            if !self.path.symlink_metadata()?.is_file() {
                return Err(invalid());
            }
            let current = read_header(&mut File::open(&self.path)?, &self.header.entry.id)?;
            if current.entry.revision != previous {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            file.persist(&self.path).map_err(|e| e.error)?;
        } else {
            file.persist_noclobber(&self.path).map_err(|e| e.error)?;
        }
        Ok(())
    }
}

impl Session {
    pub fn source_alpha(&self) -> Option<&GrayImage> {
        self.alpha.as_deref()
    }

    pub fn save_error(&self) -> Option<&'static str> {
        self.storage.as_ref()?.failure
    }

    pub fn needs_save(&self) -> bool {
        self.storage
            .as_ref()
            .is_some_and(|storage| storage.saved != Some(self.revision))
    }

    pub fn retry_save(&mut self) {
        if let Some(storage) = &mut self.storage {
            storage.failure = None;
        }
    }

    pub fn start_save(&mut self) -> Option<Save> {
        let origin = Origin::capture(self);
        let storage = self.storage.as_mut()?;
        if storage.failure.is_some()
            || storage.writing.upgrade().is_some()
            || storage.saved == Some(self.revision)
        {
            return None;
        }
        let ticket = Arc::new(());
        storage.writing = Arc::downgrade(&ticket);
        let doc = self.document.as_ref();
        let mut edits = doc.map(Document::edits);
        let matte = edits.as_mut().and_then(Edits::take_matte);
        Some(Save {
            ticket,
            path: storage.path.clone(),
            library: storage.library.clone(),
            header: Header {
                entry: Entry {
                    revision: self.revision,
                    ..storage.entry.clone()
                },
                width: self.photo.width(),
                height: self.photo.height(),
                edits,
                has_matte: matte.is_some(),
                source_alpha: self.alpha.is_some(),
                origin,
            },
            matte,
            photo: self.photo.clone(),
            alpha: self.alpha.clone(),
            mask: doc.map(|d| d.segmentation().as_raw().clone()),
            previous: storage.saved,
        })
    }

    pub fn complete_save(&mut self, done: SaveCompletion) {
        if let Some(storage) = &mut self.storage
            && storage.writing.ptr_eq(&Arc::downgrade(&done.ticket))
        {
            match done.result {
                Ok(()) => storage.saved = Some(done.entry.revision),
                Err(e) => {
                    storage.failure = Some(match e.kind() {
                        io::ErrorKind::AlreadyExists => {
                            "Project changed in another window. Export your edits as a PNG before reopening."
                        }
                        io::ErrorKind::NotFound => {
                            "Library unavailable. Reconnect storage and retry."
                        }
                        io::ErrorKind::PermissionDenied => {
                            "Library access denied. Check write permissions and retry."
                        }
                        io::ErrorKind::StorageFull => "Library full. Free up space and retry.",
                        _ => {
                            "Couldn’t save. Check Library storage and the project file, then retry or export a PNG."
                        }
                    })
                }
            }
        }
    }
}
