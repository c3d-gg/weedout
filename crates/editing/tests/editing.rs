use image::RgbImage;
use weedout_editing::Document;

#[test]
fn full_size_render_keeps_source_colors_even_under_transparency() {
    let rgb = RgbImage::from_raw(2, 2, (1..=12).collect()).unwrap();
    let doc = Document::from_alpha(2, 2, vec![0, 128, 255, 42]).unwrap();
    let result = doc.render(&rgb).unwrap();
    assert_eq!(result.dimensions(), (2, 2));
    assert_eq!(
        result.as_raw(),
        &[1, 2, 3, 0, 4, 5, 6, 128, 7, 8, 9, 255, 10, 11, 12, 42]
    );
    assert_eq!(rgb.as_raw(), &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
}

#[test]
fn reject_mismatched_buffers_and_empty_dimensions() {
    assert!(Document::from_alpha(1, 1, vec![5, 6]).is_none());
    assert!(Document::from_alpha(2, 1, vec![5]).is_none());
    assert!(Document::from_alpha(0, 1, vec![]).is_none());
    assert!(Document::from_alpha(1, 0, vec![]).is_none());
    let doc = Document::from_alpha(2, 1, vec![5, 6]).unwrap();
    assert!(doc.render(&RgbImage::new(1, 2)).is_none());
}

#[test]
fn replay_erase_and_restore_one_completed_stroke_at_a_time() {
    let mut doc = Document::from_alpha(3, 1, vec![255, 128, 0]).unwrap();
    doc.begin(0.5, 0.5, 0.5, 1., false);
    doc.paint(1.5, 0.5);
    doc.finish();
    assert_eq!(doc.mask().as_raw(), &[0, 0, 0]);
    doc.begin(1.5, 0.5, 0.5, 1., true);
    doc.finish();
    assert_eq!(doc.mask().as_raw(), &[0, 255, 0]);
    doc.undo();
    assert_eq!(doc.mask().as_raw(), &[0, 0, 0]);
    doc.undo();
    assert_eq!(doc.mask().as_raw(), &[255, 128, 0]);
    doc.redo();
    doc.redo();
    assert_eq!(doc.mask().as_raw(), &[0, 255, 0]);
    let rgb = RgbImage::from_raw(3, 1, (1..=9).collect()).unwrap();
    assert_eq!(
        doc.render(&rgb).unwrap().as_raw(),
        &[1, 2, 3, 0, 4, 5, 6, 255, 7, 8, 9, 0]
    );
}

fn doc(width: u32, data: Vec<u8>) -> Document {
    Document::from_alpha(width, data.len() as u32 / width, data).unwrap()
}

#[test]
fn morphology_and_feather_match_clipped_windows() {
    let mut d = doc(4, vec![0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0]);
    d.adjust(0, 1, 0);
    assert_eq!(d.mask().as_raw().as_slice(), &[255, 255, 255, 0].repeat(3));
    d.adjust(0, -1, 0);
    assert_eq!(d.mask().as_raw().as_slice(), &[0; 12]);
    d.adjust(0, 0, 1);
    assert_eq!(
        d.mask().as_raw().as_slice(),
        &[64, 42, 42, 0, 43, 28, 28, 0, 64, 42, 42, 0]
    );
}

#[test]
fn reopened_edits_survive_adjustments_but_undo_starts_fresh() {
    let mask = vec![0, 128, 255];
    let mut doc = Document::from_alpha(3, 1, mask.clone()).unwrap();
    doc.adjust(20, 0, 0);
    for restore in [true, false, true] {
        doc.begin(0.5, 0.5, 0.5, 1., restore);
        doc.finish();
    }
    doc.reset();
    doc.undo();
    let mut reopened = Document::reopen(3, 1, mask, doc.edits()).unwrap();
    assert_eq!(reopened.mask(), doc.mask());
    assert_eq!(reopened.settings(), (20, 0, 0));
    assert!(!reopened.can_undo() && !reopened.can_redo());
    assert!(reopened.has_history());
    reopened.adjust(0, 0, 0);
    assert_eq!(reopened.mask().as_raw(), &[255, 128, 255]);
    reopened.undo();
    assert_eq!(reopened.mask(), doc.mask());
    reopened.undo();
    assert_eq!(reopened.mask(), doc.mask());
}

#[test]
fn repeated_soft_dabs_do_not_build_up_and_fast_drags_have_no_gaps() {
    let mut d = doc(130, vec![255; 260]);
    d.begin(0.5, 0.5, 2.0, 0.0, false);
    d.paint(129.5, 0.5);
    d.paint(0.5, 0.5);
    d.finish();
    assert_eq!(&d.mask().as_raw()[..130], &[0; 130]);
    assert_eq!(&d.mask().as_raw()[130..], &[128; 130]);
    d.undo();
    assert_eq!(d.mask().as_raw(), &[255; 260]);
    d.redo();
    assert_eq!(&d.mask().as_raw()[130..], &[128; 130]);
}

#[test]
fn adjustments_are_under_brush_corrections_and_drag_is_one_edit() {
    let mut d = doc(3, vec![0, 128, 255]);
    d.begin(0.05, 0.9, 0.5, 1.0, true);
    d.finish();
    d.preview_adjust(10, 0, 0);
    d.adjust(25, 0, 0);
    assert_eq!(d.mask().as_raw().as_slice(), &[255, 170, 255]);
    d.reset();
    assert_eq!(d.mask().as_raw(), &[0, 128, 255]);
    d.undo();
    assert_eq!(d.mask().as_raw().as_slice(), &[255, 170, 255]);
    d.undo();
    assert_eq!(d.mask().as_raw().as_slice(), &[255, 128, 255]);
    d.adjust(-25, 0, 0);
    assert!(!d.can_redo());
    assert_eq!(d.mask().as_raw().as_slice(), &[255, 85, 255]);
}

#[test]
fn only_real_edits_need_protection_including_reset_and_redo_history() {
    let mut d = doc(1, vec![0]);
    d.begin(0.5, 0.5, 1., 1., false);
    d.finish();
    d.preview_adjust(50, 0, 0);
    d.adjust(0, 0, 0);
    assert!(!d.has_history());
    d.begin(0.5, 0.5, 1., 1., true);
    d.finish();
    d.undo();
    assert!(d.has_history());
    d.redo();
    d.reset();
    assert!(d.has_history());
}

#[test]
fn unfinished_gestures_change_preview_but_stay_out_of_saved_edits() {
    let mut d = doc(1, vec![128]);
    d.adjust(25, 0, 0);
    d.preview_adjust(-25, 0, 0);
    assert_eq!(d.mask().as_raw(), &[85]);
    let saved = Document::reopen(1, 1, vec![128], d.edits()).unwrap();
    assert_eq!(saved.mask().as_raw(), &[170]);
    d.finish();
    d.begin(0.5, 0.5, 0.5, 1., false);
    assert_eq!(d.mask().as_raw(), &[0]);
    let saved = Document::reopen(1, 1, vec![128], d.edits()).unwrap();
    assert_eq!(saved.mask().as_raw(), &[85]);
}

#[test]
fn render_ignores_unused_bytes_in_either_image_buffer() {
    let mut doc = Document::from_alpha(3, 1, vec![0, 128, 255]).unwrap();
    let expected = [1, 2, 3, 0, 4, 5, 6, 128, 7, 8, 9, 255];
    let padded = RgbImage::from_raw(3, 1, (1..=12).collect()).unwrap();
    assert_eq!(doc.render(&padded).unwrap().into_raw(), expected);

    assert!(doc.reprocess(image::GrayImage::from_raw(3, 1, vec![0, 128, 255, 99]).unwrap()));
    let rgb = RgbImage::from_raw(3, 1, (1..=9).collect()).unwrap();
    assert_eq!(doc.render(&rgb).unwrap().into_raw(), expected);
    assert_eq!(doc.render(&padded).unwrap().into_raw(), expected);
}

#[test]
fn render_preserves_every_channel_across_rows_and_short_images() {
    for (width, height) in [(1, 1), (2, 1), (3, 1), (3, 2), (3, 3), (3, 4), (3, 5)] {
        let photo = RgbImage::from_fn(width, height, |x, y| {
            image::Rgb([x as u8 + 1, y as u8 + 10, (x + y) as u8 + 20])
        });
        let alpha: Vec<_> = [0, 1, 127, 254, 255]
            .into_iter()
            .cycle()
            .take(photo.pixels().len())
            .collect();
        let doc = Document::from_alpha(width, height, alpha.clone()).unwrap();
        let result = doc.render(&photo).unwrap();
        assert_eq!(result.dimensions(), (width, height));
        for ((x, y, pixel), a) in result.enumerate_pixels().zip(alpha) {
            let [r, g, b] = photo[(x, y)].0;
            assert_eq!(pixel.0, [r, g, b, a]);
        }
    }
}
