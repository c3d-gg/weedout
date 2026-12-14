use reqwest::blocking::Client;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    time::Duration,
};
use tauri::Manager;

const API: &str = "https://api.github.com/repos/c3d-gg/weedout/releases/latest";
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

fn filename(version: &Version) -> Result<String> {
    let suffix = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x64.zip",
        ("linux", "x86_64") => "ubuntu-amd64.tar.gz",
        _ => return Err("unsupported"),
    };
    Ok(format!("Weedout-{version}-{suffix}"))
}

fn select(release: Release, current: &Version) -> Result<Option<(Version, Asset)>> {
    let version = Version::parse(release.tag_name.strip_prefix('v').ok_or("invalid")?)
        .map_err(|_| "invalid")?;
    if release.draft || release.prerelease || !version.pre.is_empty() || !version.build.is_empty() {
        return Err("invalid");
    }
    if version <= *current {
        return Ok(None);
    }
    let name = filename(&version)?;
    let asset = release
        .assets
        .into_iter()
        .find(|a| a.name == name)
        .ok_or("missing")?;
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
    Ok(Some((version, asset)))
}

fn client() -> Result<Client> {
    Client::builder()
        .https_only(true)
        .user_agent(concat!("Weedout/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|_| "client")
}

fn latest(client: &Client) -> Result<Option<(Version, Asset)>> {
    let response = client
        .get(API)
        .timeout(Duration::from_secs(20))
        .send()
        .map_err(|_| "offline")?
        .error_for_status()
        .map_err(|_| "service")?;
    let release = serde_json::from_reader(response.take(1 << 20)).map_err(|_| "invalid")?;
    select(release, &Version::parse(env!("CARGO_PKG_VERSION")).unwrap())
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

fn save<R: Read>(dir: &Path, asset: &Asset, fetch: impl FnOnce() -> Result<R>) -> Result<()> {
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

#[tauri::command]
pub async fn check_update() -> Result<Option<String>> {
    tauri::async_runtime::spawn_blocking(|| Ok(latest(&client()?)?.map(|(v, _)| v.to_string())))
        .await
        .map_err(|_| "check")?
}

#[tauri::command]
pub async fn download_update(app: tauri::AppHandle, version: String) -> Result<String> {
    let dir = app.path().download_dir().map_err(|_| "write")?;
    tauri::async_runtime::spawn_blocking(move || {
        let client = client()?;
        // Never accept URLs, hashes or filesystem paths from the WebView.
        let (latest, asset) = latest(&client)?.ok_or("changed")?;
        if latest.to_string() != version {
            return Err("changed");
        }
        let url = format!(
            "https://github.com/c3d-gg/weedout/releases/download/v{latest}/{}",
            asset.name
        );
        save(&dir, &asset, || {
            client
                .get(url)
                .send()
                .map_err(|_| "offline")?
                .error_for_status()
                .map_err(|_| "service")
        })?;
        Ok(asset.name)
    })
    .await
    .map_err(|_| "download")?
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Release {
        Release {
            tag_name: "v1.10.0".into(),
            draft: false,
            prerelease: false,
            assets: vec![Asset {
                name: filename(&Version::new(1, 10, 0)).unwrap(),
                size: 3,
                digest: Some(digest(&Sha256::digest(b"abc"))),
            }],
        }
    }

    #[test]
    fn only_new_stable_matching_packages() {
        assert!(select(sample(), &Version::new(1, 9, 0)).unwrap().is_some());
        assert!(select(sample(), &Version::new(1, 10, 0)).unwrap().is_none());
        assert!(select(sample(), &Version::new(2, 0, 0)).unwrap().is_none());
        let current = Version::new(0, 1, 0);
        let mut r = sample();
        r.tag_name = "v1.10.0-beta".into();
        assert!(select(r, &current).is_err());
        let mut r = sample();
        r.assets[0].name = "../bad".into();
        assert!(select(r, &current).is_err());
        let mut r = sample();
        r.assets[0].digest = None;
        assert!(select(r, &current).is_err());
    }

    #[test]
    fn downloads_verify_before_publish_and_never_clobber() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let a = sample().assets.pop().unwrap();
        for bytes in [b"xyz".as_slice(), b"ab", b"abcd"] {
            assert_eq!(save(dir, &a, || Ok(bytes)), Err("verification"));
            assert_eq!(dir.read_dir().unwrap().count(), 0);
        }
        save(dir, &a, || Ok(b"abc".as_slice())).unwrap();
        save(dir, &a, || Err::<&[u8], _>("should not download")).unwrap();
        let dest = dir.join(&a.name);
        fs::write(&dest, b"old").unwrap();
        assert_eq!(save(dir, &a, || Ok(b"abc".as_slice())), Err("exists"));
        assert_eq!(fs::read(dest).unwrap(), b"old");
    }
}
