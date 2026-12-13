use weedout_setup::{Model, Status};

const FIXTURE: Model = Model {
    size: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
};

#[test]
fn only_the_selected_file_with_verified_contents_is_ready() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("model.onnx");
    std::fs::write(dir.path().join("other.onnx"), b"abc").unwrap();
    assert_eq!(FIXTURE.status(&file), Status::Missing);
    std::fs::write(&file, b"abd").unwrap();
    assert_eq!(FIXTURE.status(&file), Status::Invalid);
    std::fs::write(&file, b"abc").unwrap();
    assert_eq!(FIXTURE.status(&file), Status::Verified);
}

#[test]
fn cancel_or_bad_response_preserves_the_install_and_retry_works() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("model.onnx");
    let mut first = FIXTURE.begin(&file).unwrap();
    assert_eq!(first.append(b"a").unwrap(), 1);
    drop(first);
    assert_eq!(FIXTURE.status(&file), Status::Missing);

    let mut retry = FIXTURE.begin(&file).unwrap();
    retry.append(b"abc").unwrap();
    retry.finish().unwrap();
    for response in [b"ab".as_slice(), b"abd", b"abcd"] {
        let mut replacement = FIXTURE.begin(&file).unwrap();
        assert!(
            replacement
                .append(response)
                .and_then(|_| replacement.finish())
                .is_err()
        );
        assert_eq!(FIXTURE.status(&file), Status::Verified);
    }
}

#[test]
fn cancelled_setup_does_not_start_a_transfer() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("lite.onnx");
    let (cancel, cancelled) = tokio::sync::mpsc::channel(1);
    cancel.try_send(()).unwrap();
    let result = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(weedout_setup::acquire(&file, cancelled, |_| {
            panic!("unexpected transfer")
        }));
    assert_eq!(result, Err("Download cancelled."));
    assert_eq!(weedout_setup::LITE.status(&file), Status::Missing);
}
#[test]
fn invalid_optional_weight_cannot_replace_an_install() {
    use weedout_setup::{MATTE, MATTE_SOURCE, Status};
    assert!(MATTE_SOURCE.ends_with("/vitmatte-small-distinctions-646.onnx"));
    assert_eq!(MATTE.size, 114423212);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vitmatte.onnx");
    std::fs::write(&path, b"previous").unwrap();
    let mut transfer = MATTE.begin(&path).unwrap();
    transfer.append(b"invalid").unwrap();
    assert!(transfer.finish().is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"previous");
    assert_eq!(MATTE.status(&path), Status::Invalid);
}
