#![cfg(target_os = "linux")]

use std::{
    fs,
    os::unix::process::ExitStatusExt,
    process::{ExitStatus, Output},
};
use weedout::{PngDestination, choose_png};

#[test]
fn zenity_requires_separate_consent_for_the_selected_png() {
    let dir = tempfile::tempdir().unwrap();

    let path = dir.path().join("a & b.PNG");
    fs::write(&path, b"original").unwrap();
    for answer in [1, 0] {
        let mut prompted = false;
        let selection = choose_png(|command| {
            let args: Vec<_> = command.get_args().collect();
            let (code, stdout) = if args.contains(&std::ffi::OsStr::new("--file-selection")) {
                (0, format!("{}\n", path.display()).into_bytes())
            } else {
                assert!(args.contains(&std::ffi::OsStr::new("--question")));
                assert!(args.contains(&std::ffi::OsStr::new("--default-cancel")));
                assert!(
                    args.iter()
                        .any(|a| a.to_string_lossy().contains(path.to_str().unwrap()))
                );
                prompted = true;
                (answer, vec![])
            };
            Ok(Output {
                status: ExitStatus::from_raw(code << 8),
                stdout,
                stderr: vec![],
            })
        })
        .unwrap();
        assert!(prompted);
        assert_eq!(
            selection,
            (answer == 0).then(|| PngDestination::Replace(path.clone()))
        );
    }
    assert_eq!(fs::read(&path).unwrap(), b"original");
}

#[test]
fn cancelling_or_selecting_a_link_never_authorizes_replacement() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new.png");
    let select = |code| {
        choose_png(|_| {
            Ok(Output {
                status: ExitStatus::from_raw(code << 8),
                stdout: if code == 0 {
                    format!("{}\n", path.display()).into_bytes()
                } else {
                    vec![]
                },
                stderr: vec![],
            })
        })
    };
    assert_eq!(select(1).unwrap(), None);
    assert_eq!(select(0).unwrap(), Some(PngDestination::New(path.clone())));
    let other = dir.path().join("other");
    fs::write(&other, b"unrelated").unwrap();
    std::os::unix::fs::symlink(&other, &path).unwrap();
    assert!(select(0).is_err());
    assert_eq!(fs::read(other).unwrap(), b"unrelated");
}
