use crate::PackageFormat;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

const LIMIT: u64 = 256 << 20;
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

pub struct Update {
    version: Version,
    asset: Asset,
}

impl Update {
    pub fn version(&self) -> &Version {
        &self.version
    }

    pub fn name(&self) -> &str {
        &self.asset.name
    }

    pub fn check(
        os: &str,
        arch: &str,
        format: PackageFormat,
        metadata: impl Read,
    ) -> Result<Option<Self>> {
        let suffix = match (os, arch, format) {
            ("windows", "x86_64", PackageFormat::Setup) => "windows-x64-setup.exe",
            ("windows", "x86_64", PackageFormat::Zip) => "windows-x64.zip",
            ("linux", "x86_64", PackageFormat::Deb) => "ubuntu-amd64.deb",
            ("linux", "x86_64", PackageFormat::TarGz) => "ubuntu-amd64.tar.gz",
            _ => return Err("unsupported"),
        };
        let release: Release =
            serde_json::from_reader(metadata.take(1 << 20)).map_err(|_| "invalid")?;
        let current = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        let version = Version::parse(release.tag_name.strip_prefix('v').ok_or("invalid")?)
            .map_err(|_| "invalid")?;
        if release.draft
            || release.prerelease
            || !version.pre.is_empty()
            || !version.build.is_empty()
        {
            return Err("invalid");
        }
        if version <= current {
            return Ok(None);
        }
        let name = format!("Weedout-{version}-{suffix}");
        let mut matches = release.assets.into_iter().filter(|a| a.name == name);
        let asset = matches.next().ok_or("missing")?;
        if matches.next().is_some() {
            return Err("invalid");
        }
        let hash = asset
            .digest
            .as_deref()
            .and_then(|d| d.strip_prefix("sha256:"))
            .ok_or("verification")?;
        if hash.len() != 64
            || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            || !(1..=LIMIT).contains(&asset.size)
        {
            return Err("verification");
        }
        Ok(Some(Self { version, asset }))
    }

    pub fn save<R: Read>(&self, dir: &Path, fetch: impl FnOnce() -> Result<R>) -> Result<()> {
        let asset = &self.asset;
        fs::create_dir_all(dir).map_err(|_| "write")?;
        let dest = dir.join(&asset.name);
        match dest.symlink_metadata() {
            Ok(meta) if meta.is_file() && meta.len() == asset.size => {
                let file = fs::File::open(dest).map_err(|_| "exists")?;
                return verify(file, std::io::sink(), asset).map_err(|_| "exists");
            }
            Ok(_) => return Err("exists"),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
            Err(_) => return Err("write"),
        }
        let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|_| "write")?;
        verify(fetch()?, &mut file, asset)?;
        file.persist_noclobber(dest).map_err(|_| "write")?;
        Ok(())
    }
}

fn digest(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{hex}")
}

fn verify(reader: impl Read, mut output: impl Write, asset: &Asset) -> Result<()> {
    let mut input = reader.take(asset.size + 1);
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    let mut size = 0;
    loop {
        let n = input.read(&mut buffer).map_err(|_| "read")?;
        if n == 0 {
            break;
        }
        size += n as u64;
        hash.update(&buffer[..n]);
        output.write_all(&buffer[..n]).map_err(|_| "write")?;
    }
    if size != asset.size || Some(digest(&hash.finalize())) != asset.digest {
        return Err("verification");
    }
    Ok(())
}
