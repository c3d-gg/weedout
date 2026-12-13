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
