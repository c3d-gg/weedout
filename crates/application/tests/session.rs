use image::{GrayImage, Luma, Rgb, RgbImage};
use weedout_application::Session;

#[test]
fn corrected_photo_round_trips_at_source_resolution() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.png");
    let output = dir.path().join("result.png");
    let photo = RgbImage::from_fn(1537, 1025, |x, y| Rgb([x as u8, y as u8, 49]));
    photo.save(&source).unwrap();
    let mut session = Session::open(image::open(&source).unwrap().into_rgb8()).unwrap();
    assert!(session.apply_mask(GrayImage::from_pixel(1537, 1025, Luma([128]))));
    session.begin(1535., 1023., 0.5, 1., false);
    session.paint(1536., 1023.);
    session.finish();
    assert!(session.undo());
    assert_eq!(session.mask().unwrap()[(1535, 1023)][0], 128);
    assert!(session.redo());
    session.export_png(&output).unwrap();
    let result = image::open(output).unwrap().into_rgba8();
    assert_eq!(result.dimensions(), (1537, 1025));
    assert_eq!(result[(1535, 1023)].0, [255, 255, 49, 0]);
    assert_eq!(result[(1536, 1023)].0, [0, 255, 49, 0]);
    assert_eq!(result[(1536, 1024)].0, [0, 0, 49, 128]);
    assert_eq!(image::open(source).unwrap().into_rgb8(), photo);
}

use weedout_application::CloseDecision::*;

fn cutout() -> Session {
    let mut s = Session::open(RgbImage::from_pixel(3, 1, Rgb([1, 2, 3]))).unwrap();
    assert!(s.apply_mask(GrayImage::from_pixel(3, 1, Luma([128]))));
    s.begin(0., 0., 0.5, 1., false);
    s.finish();
    s
}

#[test]
fn repeated_png_exports_match_the_saved_rgba_including_hidden_rgb() {
    let mut session =
        Session::open(RgbImage::from_raw(3, 1, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]).unwrap()).unwrap();
    assert!(session.apply_mask(GrayImage::from_raw(3, 1, vec![0, 127, 255]).unwrap()));
    let mut png = Vec::new();
    session
        .start_export()
        .unwrap()
        .encode_png(&mut png)
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cutout.png");
    session.export_png(&file).unwrap();
    assert_eq!(std::fs::read(file).unwrap(), png);
    let decoded = image::load_from_memory(&png).unwrap();
    let pixels = decoded.as_rgba8().unwrap();
    assert_eq!(pixels.dimensions(), (3, 1));
    assert_eq!(pixels.as_raw(), &[1, 2, 3, 0, 4, 5, 6, 127, 7, 8, 9, 255]);
}

#[test]
fn png_encoding_reports_a_short_write_even_on_the_last_byte() {
    let mut session = cutout();
    let export = session.start_export().unwrap();
    let mut complete = Vec::new();
    export.encode_png(&mut complete).unwrap();
    let mut short = vec![0; complete.len() - 1];
    assert!(export.encode_png(short.as_mut_slice()).is_err());
}

#[test]
fn interrupted_drag_never_enters_history_or_export() {
    let mut s = cutout();
    let revision = s.revision();
    assert_eq!(s.close_decision(), ConfirmDiscard);
    s.begin(1., 0., 0.5, 1., false);
    assert_eq!(s.mask().unwrap().as_raw(), &[0, 0, 128]);
    assert!(!s.undo());
    assert!(!s.apply_mask(GrayImage::from_pixel(3, 1, Luma([255]))));
    s.begin(2., 0., 0.5, 1., false);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.close_decision(), PendingGesture);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("committed.png");
    assert!(s.export_png(&path).is_err());
    assert!(!path.exists());
    s.cancel();
    assert_eq!(s.mask().unwrap().as_raw(), &[0, 128, 128]);
    assert_eq!(s.revision(), revision);
    assert!(s.undo());
    assert_eq!(s.mask().unwrap().as_raw(), &[128; 3]);
    assert!(s.redo());
    assert!(!s.redo());
}

#[test]
fn failed_export_preserves_existing_files_and_retries_the_same_edit() {
    let dir = tempfile::tempdir().unwrap();
    let occupied = dir.path().join("occupied.png");
    std::fs::write(&occupied, b"keep me").unwrap();
    let mut s = cutout();
    let revision = s.revision();
    assert!(s.export_png(&occupied).is_err());
    assert_eq!(std::fs::read(&occupied).unwrap(), b"keep me");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.close_decision(), ConfirmDiscard);
    let retry = dir.path().join("retry.png");
    s.export_png(&retry).unwrap();
    assert_eq!(
        image::open(retry).unwrap().into_rgba8()[(0, 0)].0,
        [1, 2, 3, 0]
    );
}

#[test]
fn worker_completion_only_covers_its_own_revision() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = cutout();
    let rev = s.revision();
    let job = s.start_export().unwrap();
    assert_eq!(s.close_decision(), WaitForExport);
    assert!(s.start_export().is_err());
    s.begin(1., 0., 0.5, 1., false);
    let path = dir.path().join("first.png");
    let done = job.write(&path);
    assert_eq!(s.close_decision(), WaitForExport);
    s.complete_export(done).unwrap();
    assert_eq!(s.revision(), rev);
    assert_eq!(s.close_decision(), PendingGesture);
    assert_eq!(image::open(path).unwrap().into_rgba8()[(1, 0)][3], 128);
    s.cancel();
    assert_eq!(s.close_decision(), Safe);
    let second = s.start_export().unwrap();
    s.begin(1., 0., 0.5, 1., false);
    s.finish();
    s.complete_export(second.write(&dir.path().join("second.png")))
        .unwrap();
    assert_eq!(s.close_decision(), ConfirmDiscard);
    s.export_png(&dir.path().join("latest.png")).unwrap();
    assert_eq!(s.close_decision(), Safe);
}

#[test]
fn slider_previews_can_be_abandoned_or_committed_once() {
    let mut s = cutout();
    let rev = s.revision();
    s.preview_adjust(25, 0, 0);
    assert_eq!(s.mask().unwrap().as_raw(), &[0, 170, 170]);
    assert_eq!(s.revision(), rev);
    assert_eq!(s.close_decision(), PendingGesture);
    s.cancel();
    assert_eq!(s.mask().unwrap().as_raw(), &[0, 128, 128]);
    s.preview_adjust(10, 0, 0);
    s.preview_adjust(25, 0, 0);
    s.finish();
    assert_eq!(s.revision(), rev + 1);
    assert!(s.undo());
    assert_eq!(s.mask().unwrap().as_raw(), &[0, 128, 128]);
}

#[test]
fn empty_stroke_keeps_export_current() {
    let mut s = cutout();
    let dir = tempfile::tempdir().unwrap();
    s.export_png(&dir.path().join("current.png")).unwrap();
    let revision = s.revision();
    s.begin(0., 0., 0.5, 1., false);
    s.finish();
    assert_eq!(s.revision(), revision);
    assert_eq!(s.close_decision(), Safe);
}

#[test]
fn processing_receives_the_original_photo_and_invalid_masks_leave_the_edit_intact() {
    assert!(Session::open(RgbImage::new(0, 0)).is_none());
    let mut s = cutout();
    let rev = s.revision();
    assert!(!s.apply_mask(GrayImage::new(1, 3)));
    assert_eq!(s.revision(), rev);
    assert_eq!(s.photo()[(0, 0)].0, [1, 2, 3]);
    assert_eq!(s.mask().unwrap().as_raw(), &[0, 128, 128]);
}

#[test]
fn solid_export_blends_committed_alpha_at_source_resolution() {
    let mut s = Session::open(RgbImage::from_pixel(3072, 2, Rgb([255, 0, 65]))).unwrap();
    assert!(
        s.apply_mask(GrayImage::from_fn(3072, 2, |x, _| Luma([match x {
            0 => 0,
            3071 => 128,
            _ => 255,
        }])))
    );
    let job = s.start_export().unwrap().on_background([0, 255, 64]);
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("solid.png");
    s.complete_export(job.write(&output)).unwrap();
    let pixels = image::open(output).unwrap().into_rgba8();
    assert_eq!(pixels.dimensions(), (3072, 2));
    assert_eq!(pixels[(0, 0)].0, [0, 255, 64, 255]);
    assert_eq!(pixels[(1, 0)].0, [255, 0, 65, 255]);
    assert_eq!(pixels[(3071, 1)].0, [128, 127, 65, 255]);
    assert_eq!(s.mask().unwrap()[(3071, 1)][0], 128);
}

#[test]
fn explicit_replacement_only_changes_the_selected_file() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("existing.png");
    let other = dir.path().join("other.png");
    std::fs::write(&output, b"old").unwrap();
    std::fs::write(&other, b"untouched").unwrap();
    let mut s = cutout();
    let job = s.start_export().unwrap();
    s.complete_export(job.replace(&output)).unwrap();
    assert_eq!(
        image::open(output).unwrap().into_rgba8()[(2, 0)].0,
        [1, 2, 3, 128]
    );
    assert_eq!(std::fs::read(other).unwrap(), b"untouched");
    assert_eq!(s.close_decision(), Safe);
}

#[test]
fn clipboard_uses_full_pixels_and_never_marks_private_work_saved() {
    let mut s = cutout();
    let job = s.start_export().unwrap();
    assert_eq!(s.close_decision(), WaitForExport);
    assert_eq!(job.pixels().dimensions(), (3, 1));
    assert_eq!(job.pixels()[(2, 0)].0, [1, 2, 3, 128]);
    drop(job);
    assert_eq!(s.close_decision(), ConfirmDiscard);
    assert!(s.start_export().is_ok());
}

#[test]
fn reset_requires_idle_corrections_and_keeps_private_edits_out_of_storage() {
    use weedout_application::{Edge, Mode};
    let mut s = cutout();
    let revision = s.revision();
    s.begin(1., 0., 0.5, 1., false);
    assert!(!s.reset_mask());
    assert_eq!(s.close_decision(), PendingGesture);
    s.cancel();
    s.preview_adjust(25, 0, 0);
    assert!(!s.reset_mask());
    s.cancel();
    let job = s.start_processing(Mode::Cpu).unwrap();
    assert!(!s.reset_mask());
    drop(job);
    let refinement = s.start_refinement(Edge::Clean).unwrap();
    assert!(!s.reset_mask());
    drop(refinement);
    assert_eq!(s.revision(), revision);
    assert!(s.reset_mask());
    assert_eq!(s.revision(), revision + 1);
    assert_eq!(s.mask().unwrap().as_raw(), &[128; 3]);
    assert!(!s.reset_mask());
    assert_eq!(s.revision(), revision + 1);
    assert!(s.start_save().is_none());
    assert_eq!(s.close_decision(), ConfirmDiscard);
    assert!(s.undo());
    assert_eq!(s.mask().unwrap().as_raw(), &[0, 128, 128]);
    assert!(s.undo());
    assert!(!s.reset_mask());
    assert!(s.redo() && s.redo());
}
