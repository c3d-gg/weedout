// Append only to updates.rs in a disposable export of v0.1.1.
#[cfg(test)]
#[test]
fn candidate_archives() {
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.1.1");
    let root = std::path::PathBuf::from(std::env::var_os("WEEDOUT_ARCHIVES").unwrap());
    let assets = ["windows-x64.zip", "ubuntu-amd64.tar.gz"].map(|suffix| {
        let name = format!("Weedout-0.1.2-{suffix}");
        let sidecar = fs::read_to_string(root.join(format!("{name}.sha256"))).unwrap();
        let hash = sidecar
            .trim_end()
            .strip_suffix(&format!("  {name}"))
            .unwrap();
        serde_json::json!({
            "name": name, "size": fs::metadata(root.join(&name)).unwrap().len(),
            "digest": format!("sha256:{hash}")
        })
    });
    let metadata = serde_json::json!({
        "tag_name": "v0.1.2", "draft": false, "prerelease": false, "assets": assets
    });
    let release = || serde_json::from_value(metadata.clone()).unwrap();
    let current = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
    let (version, asset) = select(release(), &current).unwrap().unwrap();
    assert_eq!(version, Version::new(0, 1, 2));
    assert!(select(release(), &version).unwrap().is_none());
    let expected = if cfg!(windows) {
        &assets[0]
    } else {
        &assets[1]
    };
    assert_eq!(asset.name, expected["name"]);
    let bytes = fs::read(root.join(&asset.name)).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let dest = dir.join(&asset.name);
    let mut corrupt = bytes.clone();
    corrupt[0] ^= 1;
    let mut extra = bytes.clone();
    extra.push(0);
    for bad in [&corrupt[..], &bytes[1..], &extra[..]] {
        assert_eq!(save(dir, &asset, || Ok(bad)), Err("verification"));
        assert_eq!(dir.read_dir().unwrap().count(), 0);
    }
    save(dir, &asset, || Ok(bytes.as_slice())).unwrap();
    let no_fetch = || -> Result<&[u8]> { panic!("existing file fetched again") };
    save(dir, &asset, no_fetch).unwrap();
    assert!(fs::read(&dest).unwrap() == bytes);
    for existing in [&corrupt[..], b"unrelated"] {
        fs::write(&dest, existing).unwrap();
        assert_eq!(save(dir, &asset, no_fetch), Err("exists"));
        assert!(fs::read(&dest).unwrap() == existing);
    }
    assert_eq!(dir.read_dir().unwrap().count(), 1);
}
