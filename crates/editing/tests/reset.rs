use image::{GrayImage, Rgb, RgbImage};
use weedout_editing::Document;

#[test]
fn reset_preserves_current_matte_and_restores_all_corrections_in_one_undo() {
    let photo = RgbImage::from_fn(3, 1, |x, _| {
        Rgb([[0, 0, 255], [128, 0, 127], [255, 0, 0]][x as usize])
    });
    let mut doc = Document::from_alpha(3, 1, vec![255; 3]).unwrap();
    doc.refine(true, Some(vec![255; 3])).unwrap();
    assert!(doc.reprocess(GrayImage::from_raw(3, 1, vec![0, 128, 255]).unwrap()));
    doc.refine(true, Some(vec![0, 96, 255])).unwrap();
    let automatic = doc.render(&photo).unwrap();
    doc.adjust(15, 1, 2);
    doc.begin(2., 0., 0.5, 1., false);
    doc.finish();
    doc.begin(0., 0., 0.5, 1., true);
    doc.finish();
    let corrected = doc.render(&photo).unwrap();
    assert_ne!(automatic, corrected);

    doc.reset();
    assert_eq!(doc.render(&photo).unwrap(), automatic);
    assert_eq!(doc.settings(), (0, 0, 0));
    assert_eq!(doc.refinement(), "matte");
    assert_eq!(doc.segmentation().as_raw(), &[0, 128, 255]);
    doc.reset();
    doc.undo();
    assert_eq!(doc.settings(), (15, 1, 2));
    assert_eq!(doc.render(&photo).unwrap(), corrected);
    doc.redo();
    assert_eq!(doc.render(&photo).unwrap(), automatic);
    let reopened = Document::reopen(3, 1, vec![0, 128, 255], doc.edits()).unwrap();
    assert_eq!(reopened.render(&photo).unwrap(), automatic);
}

#[test]
fn switching_releases_inactive_rgb_and_replays_cleaned_pixels_in_both_directions() {
    let photo = RgbImage::from_fn(3, 1, |x, _| {
        Rgb([[0, 0, 255], [128, 0, 127], [255, 0, 0]][x as usize])
    });
    let mut doc = Document::from_alpha(3, 1, vec![0, 128, 255]).unwrap();
    doc.refine(true, None).unwrap();
    let before = doc.render(&photo).unwrap();
    assert!(doc.foreground_cached());
    assert!(doc.reprocess(GrayImage::from_raw(3, 1, vec![255, 128, 0]).unwrap()));
    doc.refine(true, None).unwrap();
    let after = doc.render(&photo).unwrap();
    assert_ne!(before, after);
    doc.undo();
    doc.undo();
    assert!(!doc.foreground_cached());
    assert_eq!(doc.render(&photo).unwrap(), before);
    doc.redo();
    doc.redo();
    assert!(!doc.foreground_cached());
    assert_eq!(doc.render(&photo).unwrap(), after);
}

#[test]
fn large_images_keep_fewer_replacements_but_the_previous_one_remains_undoable() {
    // Four megapixels allow sixteen groups in the 192 MiB mask budget.
    let mut doc = Document::from_alpha(2048, 2048, vec![0; 2048 * 2048]).unwrap();
    for i in 1..=20 {
        assert!(doc.reprocess(GrayImage::from_pixel(2048, 2048, image::Luma([i]))));
    }
    for i in (5..=20).rev() {
        assert_eq!(doc.mask()[(0, 0)][0], i);
        assert_eq!(doc.can_undo(), i > 5);
        doc.undo();
    }
    doc.redo();
    assert_eq!(doc.mask()[(0, 0)][0], 6);
}
