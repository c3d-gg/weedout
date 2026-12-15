use serde_json::json;
use weedout::{PackageFormat, Update, UpdateError};

const PACKAGES: [(&str, PackageFormat, &str); 4] = [
    ("windows", PackageFormat::Setup, "windows-x64-setup.exe"),
    ("windows", PackageFormat::Zip, "windows-x64.zip"),
    ("linux", PackageFormat::Deb, "ubuntu-amd64.deb"),
    ("linux", PackageFormat::TarGz, "ubuntu-amd64.tar.gz"),
];

fn release() -> serde_json::Value {
    let assets = PACKAGES.map(|(_, _, suffix)| {
        json!({
            "name": format!("Weedout-2.0.0-{suffix}"),
            "size": 3,
            "digest": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        })
    });
    json!({"tag_name":"v2.0.0", "draft":false, "prerelease":false, "assets":assets})
}

#[test]
fn each_copy_selects_its_own_package() {
    let metadata = release().to_string();
    for (os, format, suffix) in PACKAGES {
        let update = Update::check(os, "x86_64", format, metadata.as_bytes())
            .unwrap()
            .unwrap();
        assert_eq!(update.name(), format!("Weedout-2.0.0-{suffix}"));
        assert_eq!(update.version().to_string(), "2.0.0");
    }
}

#[test]
fn installed_and_portable_copies_share_a_profile_and_downloads() {
    use std::{env, fs, process::Command};
    if let Ok(expected) = env::var("WEEDOUT_TEST_ASSET") {
        let update = Update::current(|| Ok(std::io::Cursor::new(release().to_string())))
            .unwrap()
            .unwrap();
        assert_eq!(update.name(), expected);
        update
            .save(&env::current_dir().unwrap(), || Ok(b"abc".as_slice()))
            .unwrap();
        return;
    }
    let scratch = tempfile::tempdir().unwrap();
    let profile = scratch.path().join("profile");
    fs::create_dir(&profile).unwrap();
    let markers = if cfg!(windows) {
        ["setup", "zip"]
    } else {
        ["deb", "tar.gz"]
    };
    for (marker, (_, _, suffix)) in markers
        .into_iter()
        .zip(PACKAGES.into_iter().filter(|p| p.0 == env::consts::OS))
    {
        let copy = scratch.path().join(marker);
        fs::create_dir(&copy).unwrap();
        let exe = copy.join(format!("probe{}", env::consts::EXE_SUFFIX));
        fs::copy(env::current_exe().unwrap(), &exe).unwrap();
        fs::write(copy.join("PACKAGE_FORMAT"), format!("{marker}\n")).unwrap();
        let asset = format!("Weedout-2.0.0-{suffix}");
        assert!(
            Command::new(exe)
                .args([
                    "--exact",
                    "installed_and_portable_copies_share_a_profile_and_downloads"
                ])
                .current_dir(&profile)
                .env("HOME", &profile)
                .env("USERPROFILE", &profile)
                .env("WEEDOUT_TEST_ASSET", &asset)
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(fs::read(profile.join(asset)).unwrap(), b"abc");
    }
    assert_eq!(fs::read_dir(profile).unwrap().count(), 2);
}

#[test]
fn ambiguous_assets_are_not_offered() {
    let mut metadata = release();
    metadata["assets"][1] = metadata["assets"][0].clone();
    assert!(matches!(
        Update::check(
            "windows",
            "x86_64",
            PackageFormat::Setup,
            metadata.to_string().as_bytes()
        ),
        Err(UpdateError::Invalid)
    ));
}

#[test]
fn only_new_stable_matching_packages() {
    let check = |metadata: &serde_json::Value| {
        Update::check(
            "windows",
            "x86_64",
            PackageFormat::Setup,
            metadata.to_string().as_bytes(),
        )
    };
    let mut metadata = release();
    for tag in [concat!("v", env!("CARGO_PKG_VERSION")), "v0.0.0"] {
        metadata["tag_name"] = json!(tag);
        assert!(check(&metadata).unwrap().is_none());
    }
    metadata["tag_name"] = json!("v2.0.0-beta");
    assert!(matches!(check(&metadata), Err(UpdateError::Invalid)));

    let mut metadata = release();
    metadata["assets"][0]["name"] = json!("Weedout-2.0.0-windows-arm64-setup.exe");
    assert!(matches!(check(&metadata), Err(UpdateError::Missing)));
    let mut metadata = release();
    metadata["assets"][0]["digest"] = json!(null);
    assert!(matches!(check(&metadata), Err(UpdateError::Verification)));
    let data = release().to_string();
    for (os, arch) in [("linux", "x86_64"), ("windows", "aarch64")] {
        assert!(matches!(
            Update::check(os, arch, PackageFormat::Setup, data.as_bytes()),
            Err(UpdateError::Unsupported)
        ));
    }
}

#[test]
fn uppercase_sha256_verifies_new_and_existing_downloads() {
    let mut metadata = release();
    metadata["assets"][0]["digest"] =
        json!("sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD");
    let update = Update::check(
        "windows",
        "x86_64",
        PackageFormat::Setup,
        metadata.to_string().as_bytes(),
    )
    .unwrap()
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    update.save(dir.path(), || Ok(b"abc".as_slice())).unwrap();
    update
        .save(dir.path(), || Err::<&[u8], _>(UpdateError::Read))
        .unwrap();
}

#[test]
fn only_verified_downloads_appear_and_existing_files_survive() {
    use std::io::{self, Read};
    struct Disconnected;
    impl Read for Disconnected {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }

    let metadata = release().to_string();
    for (os, format, _) in PACKAGES {
        let update = Update::check(os, "x86_64", format, metadata.as_bytes())
            .unwrap()
            .unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path();
        let dest = dir.join(update.name());
        for bytes in [b"xyz".as_slice(), b"ab", b"abcd"] {
            assert_eq!(
                update.save(dir, || Ok(bytes)),
                Err(UpdateError::Verification)
            );
            assert_eq!(dir.read_dir().unwrap().count(), 0);
        }
        assert_eq!(
            update.save(dir, || Ok(b"ab".as_slice().chain(Disconnected))),
            Err(UpdateError::Read)
        );
        assert_eq!(dir.read_dir().unwrap().count(), 0);
        update.save(dir, || Ok(b"abc".as_slice())).unwrap();
        let no_fetch = || -> Result<&[u8], UpdateError> { panic!("existing file fetched again") };
        update.save(dir, no_fetch).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"abc");
        for existing in [b"old".as_slice(), b"unrelated"] {
            std::fs::write(&dest, existing).unwrap();
            assert_eq!(update.save(dir, no_fetch), Err(UpdateError::Exists));
            assert_eq!(std::fs::read(&dest).unwrap(), existing);
        }
    }
}

#[test]
#[ignore = "requires all four current packages and SHA-256 sidecars in WEEDOUT_PACKAGES"]
fn candidate_packages() {
    use std::fs;
    let root = std::path::PathBuf::from(std::env::var_os("WEEDOUT_PACKAGES").unwrap());
    let mut metadata = release();
    let paths = PACKAGES
        .map(|(_, _, suffix)| root.join(format!("Weedout-{}-{suffix}", env!("CARGO_PKG_VERSION"))));
    // Only the release metadata uses a future version. Stream the unmodified candidate files.
    for (asset, path) in metadata["assets"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(&paths)
    {
        let name = path.file_name().unwrap().to_str().unwrap();
        let sidecar = fs::read_to_string(root.join(format!("{name}.sha256"))).unwrap();
        let hash = sidecar
            .trim_end()
            .strip_suffix(&format!("  {name}"))
            .unwrap();
        asset["size"] = json!(fs::metadata(path).unwrap().len());
        asset["digest"] = json!(format!("sha256:{hash}"));
    }
    let data = metadata.to_string();
    let downloads = tempfile::tempdir().unwrap();
    for ((os, format, suffix), path) in PACKAGES.into_iter().zip(paths) {
        let update = Update::check(os, "x86_64", format, data.as_bytes())
            .unwrap()
            .unwrap();
        assert_eq!(update.name(), format!("Weedout-2.0.0-{suffix}"));
        update
            .save(downloads.path(), || Ok(fs::File::open(path).unwrap()))
            .unwrap();
    }
}
