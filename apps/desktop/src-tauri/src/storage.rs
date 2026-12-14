use std::{fs, io, path::Path};
use weedout_setup::{Asset, ModelPaths};

#[derive(Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Component {
    Nvidia,
    #[serde(untagged)]
    Model(Asset),
}

pub struct Storage<'a> {
    models: &'a Path,
    cuda: &'a Path,
    external: Option<&'a Path>,
}

impl<'a> Storage<'a> {
    pub fn new(models: &'a Path, cuda: &'a Path, external: Option<&'a Path>) -> Self {
        Self {
            models,
            cuda,
            external,
        }
    }

    fn paths(&self, component: Component) -> Vec<std::path::PathBuf> {
        match component {
            Component::Model(asset) => {
                vec![ModelPaths::new(self.models, None).path(asset).to_owned()]
            }
            Component::Nvidia => weedout_acceleration::filenames()
                .map(|name| self.cuda.join(name))
                .collect(),
        }
    }

    pub fn bytes(&self, component: Component) -> io::Result<u64> {
        if self.external.is_some()
            && matches!(
                component,
                Component::Model(Asset::Segmenter(weedout_setup::SegmenterId::Lite))
            )
        {
            return Err(protected());
        }
        self.paths(component)
            .iter()
            .map(|path| self.file_size(path))
            .sum()
    }

    fn file_size(&self, path: &Path) -> io::Result<u64> {
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e),
        };
        if !meta.is_file() || !path.is_absolute() {
            return Err(protected());
        }
        check_path(path)?;
        if let Some(external) = self.external
            && external.try_exists()?
            && external.canonicalize()? == path.canonicalize()?
        {
            return Err(protected());
        }
        check_links(&fs::File::open(path)?)?;
        Ok(meta.len())
    }

    /// Only for the default app-local root. Never walk directories or infer
    /// ownership from an extension, model hash mismatch or last-use time.
    pub fn cleanup_abandoned(root: &Path) {
        for (folder, prefix) in [
            ("models", ".weedout-model-v1-"),
            ("cuda12-v1", ".weedout-cuda-v1-"),
        ] {
            let dir = root.join(folder);
            if check_path(&dir).is_err() {
                continue;
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(token) = name
                    .to_str()
                    .and_then(|s| s.strip_prefix(prefix))
                    .and_then(|s| s.strip_suffix(".part"))
                else {
                    continue;
                };
                if token.len() == 24 && token.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    // An inaccessible or live transfer can wait for another launch.
                    let _ = discard_abandoned(&entry.path());
                }
            }
        }
    }

    pub fn remove(&self, component: Component, expected: u64) -> io::Result<()> {
        if expected == 0 || self.bytes(component)? != expected {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Files changed"));
        }
        // Acquire the entire set before changing anything, including damaged installs.
        let mut files = Vec::new();
        for path in self.paths(component) {
            if !path.try_exists()? {
                continue;
            }
            let file = exclusive_file(&path)?;
            files.push((path, file));
        }
        let mut total = 0;
        for (_, file) in &files {
            total += file.metadata()?.len();
        }
        if total != expected {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Files changed"));
        }
        #[cfg(windows)]
        mark_set(files.len(), |i, delete| {
            mark_for_deletion(&files[i].1, delete)
        })?;
        #[cfg(unix)]
        for (path, _) in &files {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

fn check_path(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(protected());
    }
    for ancestor in path.ancestors() {
        let info = fs::symlink_metadata(ancestor)?;
        if info.is_symlink() {
            return Err(protected());
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if info.file_attributes() & 0x400 != 0 {
                return Err(protected());
            }
        }
    }
    Ok(())
}

fn exclusive_file(path: &Path) -> io::Result<fs::File> {
    check_path(path)?;
    if !path.symlink_metadata()?.is_file() {
        return Err(protected());
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::*;
        options
            .share_mode(0)
            .access_mode(FILE_GENERIC_READ | DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    check_links(&file)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(protected());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(protected());
        }
    }
    file.try_lock()?;
    Ok(file)
}

fn discard_abandoned(path: &Path) -> io::Result<()> {
    const GRACE: std::time::Duration = std::time::Duration::from_secs(24 * 3600);
    // Don't contend with a new writer between staging-file creation and locking.
    if path
        .symlink_metadata()?
        .modified()?
        .elapsed()
        .unwrap_or_default()
        < GRACE
    {
        return Ok(());
    }
    let file = exclusive_file(path)?;
    let meta = file.metadata()?;
    if meta.modified()?.elapsed().unwrap_or_default() < GRACE {
        return Ok(());
    }
    #[cfg(windows)]
    {
        check_path(path.parent().ok_or_else(protected)?)?;
        mark_for_deletion(&file, true)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        check_path(path)?;
        let current = path.symlink_metadata()?;
        if (meta.dev(), meta.ino()) != (current.dev(), current.ino()) || current.nlink() != 1 {
            return Err(protected());
        }
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(any(windows, test))]
fn mark_set(count: usize, mut mark: impl FnMut(usize, bool) -> io::Result<()>) -> io::Result<()> {
    for i in 0..count {
        if let Err(error) = mark(i, true) {
            // Keep every handle open and try every rollback even if one fails.
            let mut incomplete = false;
            for previous in (0..i).rev() {
                if mark(previous, false).is_err() && mark(previous, false).is_err() {
                    incomplete = true;
                }
            }
            if incomplete {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Incomplete rollback",
                ));
            }
            return Err(error);
        }
    }
    Ok(())
}

#[test]
fn rollback_retries_and_continues_after_an_unrecoverable_error() {
    let mut pending = [false; 4];
    let mut retries = 0;
    let result = mark_set(4, |i, delete| {
        if i == 2 && !delete {
            retries += 1;
        }
        if i == 3 || (i == 2 && retries == 1) || (i == 1 && !delete) {
            return Err(io::Error::other("simulated failure"));
        }
        pending[i] = delete;
        Ok(())
    });
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);
    assert_eq!(pending, [false, true, false, false]);
}

#[cfg(windows)]
fn mark_for_deletion(file: &fs::File, delete: bool) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::*;
    let info = FILE_DISPOSITION_INFO { DeleteFile: delete };
    // SAFETY: info matches FileDispositionInfo and the exclusive handle stays live
    // until all files have been marked successfully or the operation is rolled back.
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            (&info as *const FILE_DISPOSITION_INFO).cast(),
            size_of_val(&info) as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn protected() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "External or shared file")
}

fn check_links(file: &fs::File) -> io::Result<()> {
    #[cfg(windows)]
    let count = {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::*;
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the handle remains open and info is writable for the call.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
            return Err(io::Error::last_os_error());
        }
        info.nNumberOfLinks
    };
    #[cfg(unix)]
    let count = {
        use std::os::unix::fs::MetadataExt;
        file.metadata()?.nlink()
    };
    if count != 1 {
        return Err(protected());
    }
    Ok(())
}
