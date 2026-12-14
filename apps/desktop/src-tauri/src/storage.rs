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
        if let Some(external) = self.external
            && external.try_exists()?
            && external.canonicalize()? == path.canonicalize()?
        {
            return Err(protected());
        }
        check_links(&fs::File::open(path)?)?;
        Ok(meta.len())
    }

    pub fn remove(&self, component: Component, expected: u64) -> io::Result<()> {
        if expected == 0 || self.bytes(component)? != expected {
            return Err(io::Error::other("Files changed"));
        }
        // Acquire the entire set before changing anything, including damaged installs.
        let mut files = Vec::new();
        for path in self.paths(component) {
            if !path.try_exists()? {
                continue;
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
            let file = options.open(&path)?;
            check_links(&file)?;
            if !file.metadata()?.is_file() {
                return Err(protected());
            }
            file.try_lock()?;
            files.push((path, file));
        }
        let mut total = 0;
        for (_, file) in &files {
            total += file.metadata()?.len();
        }
        if total != expected {
            return Err(io::Error::other("Files changed"));
        }
        #[cfg(windows)]
        for (i, (_, file)) in files.iter().enumerate() {
            if let Err(error) = mark_for_deletion(file, true) {
                for (_, previous) in &files[..i] {
                    mark_for_deletion(previous, false)?;
                }
                return Err(error);
            }
        }
        #[cfg(unix)]
        for (path, _) in &files {
            fs::remove_file(path)?;
        }
        Ok(())
    }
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
