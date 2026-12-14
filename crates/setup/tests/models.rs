use weedout_setup::{Model, Status};

const FIXTURE: Model = Model {
    size: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    license: None,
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
fn verified_segmenters_retain_the_complete_author_notice() {
    use weedout_setup::SegmenterId::{General, Lite, Portrait};
    let dir = tempfile::tempdir().unwrap();
    for id in [Lite, General, Portrait] {
        let file = dir.path().join(id.filename());
        let notice = file.with_extension("onnx.LICENSE.txt");
        let model = Model {
            size: 3,
            sha256: FIXTURE.sha256,
            ..id.release().0
        };
        let mut bad = model.begin(&file).unwrap();
        bad.append(b"abd").unwrap();
        assert!(bad.finish().is_err());
        assert!(!notice.exists());
        let mut transfer = model.begin(&file).unwrap();
        transfer.append(b"abc").unwrap();
        transfer.finish().unwrap();
        assert_eq!(model.status(&file), Status::Verified);
        let text = std::fs::read_to_string(notice)
            .unwrap()
            .replace("\r\n", "\n");
        use sha2::{Digest, Sha256};
        // Upstream LICENSE blob 485921e8271834871ff2baafb892b79ef6a75e75.
        assert_eq!(
            Sha256::digest(text.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "92a7089e0915fc32bc40067560b398f1e6a7a5958abd7d04eda393629a5acefb"
        );
        assert!(text.contains("Copyright (c) 2024 ZhengPeng"));
    }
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
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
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

#[test]
fn general_has_its_own_verified_release_and_install_path() {
    use weedout_setup::SegmenterId::{General, Lite};
    let (model, source) = General.release();
    assert_eq!(model.size, 972_666_916);
    assert_eq!(
        model.sha256,
        "58f621f00f5d756097615970a88a791584600dcf7c45b18a0a6267535a1ebd3c"
    );
    assert_eq!(
        source,
        "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-epoch_244.onnx"
    );
    assert_eq!(General.filename(), "birefnet-general.onnx");
    assert_eq!(Lite.filename(), "birefnet-general-lite.onnx");
    let (lite, source) = Lite.release();
    assert_eq!(lite.size, 224_005_088);
    assert_eq!(
        lite.sha256,
        "5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333"
    );
    assert_eq!(
        source,
        "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx"
    );
}

#[test]
fn general_requires_memory_and_either_eligible_auto_or_enough_threads() {
    use weedout_setup::{
        SegmenterId::{General, Lite},
        recommend,
    };
    assert_eq!(recommend(false, true, 4, Some(16)), General);
    assert_eq!(recommend(true, true, 4, Some(16)), Lite);
    assert_eq!(recommend(true, false, 8, Some(16)), General);
    assert_eq!(recommend(false, false, 7, Some(16)), Lite);
    assert_eq!(recommend(false, true, 16, Some(8)), Lite);
    assert_eq!(recommend(false, true, 16, None), Lite);
}

#[test]
fn catalog_distinguishes_removal_from_refinement() {
    use weedout_setup::{Asset, SegmenterId};
    let entries = weedout_setup::catalog();
    for id in [
        SegmenterId::Lite,
        SegmenterId::General,
        SegmenterId::Portrait,
    ] {
        let entry = entries.iter().find(|e| e.label == id.label()).unwrap();
        assert!(matches!(entry.id, Asset::Segmenter(value) if value == id));
        assert!(!entry.refinement);
        assert!(!entry.purpose.is_empty());
        assert!(!entry.notice.is_empty());
        assert!(entry.notice.contains("ZhengPeng"));
        assert!(entry.notice.contains("MIT"));
        assert!(entry.notice.contains("training data"));
        for link in [
            "BiRefNet v1",
            "MIT for weights",
            "MIT notice",
            "rembg release",
        ] {
            assert!(entry.references.contains(&link));
        }
    }
    let matte = entries
        .iter()
        .find(|e| matches!(e.id, Asset::Matte))
        .unwrap();
    assert!(matte.refinement);
    for term in [
        "Hust Vision Lab",
        "Daniel Gatis",
        "Apache-2.0",
        "conversion rights remain unresolved",
    ] {
        assert!(matte.notice.contains(term));
    }
}

#[test]
fn portrait_uses_the_epoch_150_release() {
    use weedout_setup::SegmenterId::Portrait;
    let (model, source) = Portrait.release();
    assert_eq!(model.size, 972_666_916);
    assert_eq!(
        model.sha256,
        "1ba1c8ff5a7bbfadc8d8d13fb11d7be793f91f23d9d466549e37a854f6668f99"
    );
    assert_eq!(
        source,
        "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-portrait-epoch_150.onnx"
    );
    assert_eq!(Portrait.filename(), "birefnet-portrait.onnx");
}

#[test]
fn model_directory_and_lite_override_resolve_every_catalog_entry() {
    use std::path::Path;
    use weedout_setup::{Asset, ModelPaths, SegmenterId::*};
    let root = Path::new("models");
    let paths = ModelPaths::new(root, Some("override.onnx".into()));
    assert_eq!(
        paths.path(Asset::Segmenter(Lite)),
        Path::new("override.onnx")
    );
    assert_eq!(
        paths.path(Asset::Segmenter(General)),
        root.join("birefnet-general.onnx")
    );
    assert_eq!(
        paths.path(Asset::Segmenter(Portrait)),
        root.join("birefnet-portrait.onnx")
    );
    assert_eq!(paths.path(Asset::Matte), root.join("vitmatte.onnx"));
    assert_eq!(
        ModelPaths::new(root, None).path(Asset::Segmenter(Lite)),
        root.join("birefnet-general-lite.onnx")
    );
}

#[test]
fn fine_detail_is_withheld_before_storage_or_network_access() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("existing");
    std::fs::write(&file, b"previous").unwrap();
    // A file as the parent prevents a real transfer even if the policy regresses.
    let path = file.join("vitmatte.onnx");
    let (_cancel, cancelled) = tokio::sync::mpsc::channel(1);
    let result = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(weedout_setup::download(
            weedout_setup::Asset::Matte,
            &path,
            cancelled,
            |_| panic!("unexpected transfer"),
        ));
    assert_eq!(
        result,
        Err("ViTMatte downloads are unavailable while conversion rights are under review.")
    );
}
