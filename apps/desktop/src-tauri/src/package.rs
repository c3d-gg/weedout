#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageFormat {
    Setup,
    Deb,
    Zip,
    TarGz,
}

impl PackageFormat {
    /// Read only this copy's marker. An unpackaged or damaged copy has no known format.
    pub fn current() -> Option<Self> {
        let marker = std::env::current_exe()
            .ok()?
            .with_file_name("PACKAGE_FORMAT");
        match std::fs::read(marker).ok()?.as_slice() {
            b"zip\n" => Some(Self::Zip),
            b"tar.gz\n" => Some(Self::TarGz),
            b"setup\n" => Some(Self::Setup),
            b"deb\n" => Some(Self::Deb),
            _ => None,
        }
    }
}
