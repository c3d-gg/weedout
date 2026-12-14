use weedout_acceleration::supported;

#[test]
fn recognize_a_compatible_primary_gpu() {
    assert!(!supported(""));
    assert!(!supported("N/A, 621.47"));
    assert!(!supported("6.1, 621.47\n12.0, 621.47"));
    assert!(!supported("8.6, 512.00"));
    assert!(supported("12.0, 621.47"));
}

use weedout_acceleration::{self as cuda, NvidiaStatus, State};

#[test]
fn missing_and_corrupt_installations_stay_unavailable_and_untouched() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(cuda::inspect(dir.path()), State::Missing);
    assert_eq!(
        cuda::inspect(dir.path()).status(),
        NvidiaStatus::Unavailable
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);

    let old = dir.path().join("nvrtc64_120_0.dll");
    std::fs::write(&old, b"old").unwrap();
    assert_eq!(cuda::inspect(dir.path()), State::Damaged);
    assert_eq!(
        cuda::inspect(dir.path()).status(),
        NvidiaStatus::Unavailable
    );
    assert_eq!(std::fs::read(&old).unwrap(), b"old");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}
