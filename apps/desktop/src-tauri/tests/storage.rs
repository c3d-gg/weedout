use std::fs;
use weedout::{Component, Storage};
use weedout_setup::{Asset, SegmenterId};

#[test]
fn removal_rechecks_size_and_preserves_unrelated_files_across_restart() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let storage = || Storage::new(dir, dir, None);
    let general = Component::Model(Asset::Segmenter(SegmenterId::General));
    let file = dir.join("birefnet-general.onnx");
    fs::write(&file, b"damaged").unwrap();
    fs::write(dir.join("private.png"), b"photo").unwrap();
    assert_eq!(storage().bytes(general).unwrap(), 7);
    assert_eq!(
        storage().remove(general, 8).unwrap_err().kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert_eq!(fs::read(&file).unwrap(), b"damaged");
    storage().remove(general, 7).unwrap();
    assert_eq!(storage().bytes(general).unwrap(), 0);
    assert!(!file.exists());
    assert_eq!(fs::read(dir.join("private.png")).unwrap(), b"photo");
}

#[test]
fn external_overrides_and_shared_files_are_protected() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let general = Component::Model(Asset::Segmenter(SegmenterId::General));
    let lite = Component::Model(Asset::Segmenter(SegmenterId::Lite));
    let file = dir.join("birefnet-general.onnx");
    let other = dir.join("birefnet-general-lite.onnx");
    fs::write(&file, b"external").unwrap();
    fs::write(&other, b"other").unwrap();
    let storage = Storage::new(dir, dir, Some(&file));
    assert!(storage.remove(general, 8).is_err());
    assert!(storage.remove(lite, 5).is_err());
    fs::hard_link(&file, dir.join("shared")).unwrap();
    assert!(Storage::new(dir, dir, None).remove(general, 8).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"external");
    assert_eq!(fs::read(&other).unwrap(), b"other");
}

#[test]
fn locked_runtime_keeps_the_entire_installation_until_retry() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let storage = Storage::new(dir, dir, None);
    let cuda: Component = serde_json::from_str(r#""nvidia""#).unwrap();
    let first = dir.join("nvrtc-builtins64_129.dll");
    let second = dir.join("nvrtc64_120_0.dll");
    let private = dir.join("other.dll");
    for path in [&first, &second, &private] {
        fs::write(path, b"dll").unwrap();
    }
    assert_eq!(storage.bytes(cuda).unwrap(), 6);
    let locked = fs::File::open(&second).unwrap();
    locked.lock().unwrap();
    assert!(storage.remove(cuda, 6).is_err());
    assert_eq!(fs::read(&first).unwrap(), b"dll");
    drop(locked);
    storage.remove(cuda, 6).unwrap();
    assert!(!first.exists() && !second.exists());
    assert_eq!(fs::read(&private).unwrap(), b"dll");
}
