use weedout_acceleration::supported;

#[test]
fn only_offer_download_for_a_compatible_primary_gpu() {
    assert!(!supported(""));
    assert!(!supported("N/A, 621.47"));
    assert!(!supported("6.1, 621.47\n12.0, 621.47"));
    assert!(!supported("8.6, 512.00"));
    assert!(supported("12.0, 621.47"));
}

use weedout_acceleration::{self as cuda, State};

#[test]
fn declined_install_and_repair_never_request_a_package() {
    let dir = tempfile::tempdir().unwrap();
    for state in [State::Missing, State::Damaged] {
        assert_eq!(cuda::inspect(dir.path()), state);
        let error = cuda::install(
            dir.path(),
            false,
            |_| -> std::io::Result<std::io::Empty> { panic!("unexpected acquisition") },
            |_| true,
        )
        .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(cuda::inspect(dir.path()), state);
        std::fs::write(dir.path().join("nvrtc64_120_0.dll"), b"old").unwrap();
    }
}

#[test]
fn interrupted_repair_keeps_previous_files_and_offers_retry() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("nvrtc64_120_0.dll");
    std::fs::write(&old, b"old").unwrap();
    let error = cuda::install(
        dir.path(),
        true,
        |_| Ok(&b"partial"[..]),
        |bytes| bytes == 0,
    )
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Interrupted);
    assert_eq!(std::fs::read(&old).unwrap(), b"old");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    assert_eq!(cuda::inspect(dir.path()), State::Damaged);
    assert_eq!(cuda::inspect(dir.path()).action(), "Repair");
}

#[test]
#[ignore = "requires pinned Windows wheels in WEEDOUT_WHEELS and 4 GB free"]
fn clean_install_and_offline_reuse() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(cuda::inspect(dir.path()), State::Missing);
    let wheels = std::path::PathBuf::from(std::env::var_os("WEEDOUT_WHEELS").unwrap());
    cuda::install(
        dir.path(),
        true,
        |url| std::fs::File::open(wheels.join(url.rsplit('/').next().unwrap())),
        |_| true,
    )
    .unwrap();
    assert_eq!(cuda::inspect(dir.path()), State::Verified);
    let mut reports = Vec::new();
    cuda::install(
        dir.path(),
        true,
        |_| -> std::io::Result<std::fs::File> { panic!("offline") },
        |n| {
            reports.push(n);
            true
        },
    )
    .unwrap();
    assert!(reports.is_sorted());
    assert_eq!(reports.last(), Some(&cuda::size()));
    let target = dir.path().join("cudart64_12.dll");
    std::fs::write(&target, b"old").unwrap();
    let mut repair = || {
        reports.clear();
        cuda::install(
            dir.path(),
            true,
            |url| {
                assert!(url.contains("nvidia_cuda_runtime"));
                std::fs::File::open(wheels.join(url.rsplit('/').next().unwrap()))
            },
            |n| {
                reports.push(n);
                true
            },
        )
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let locked = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&target)
            .unwrap();
        let message = repair().unwrap_err().to_string();
        assert!(
            message.contains("cudart64_12.dll") && message.contains("close"),
            "{message}"
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        drop(locked);
    }
    repair().unwrap();
    assert!(reports.is_sorted());
    assert_eq!(reports.last(), Some(&cuda::size()));
    assert_eq!(cuda::inspect(dir.path()), State::Verified);
}
