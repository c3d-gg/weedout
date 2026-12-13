use image::{Rgb, RgbImage};
use weedout_editing::Document;

#[test]
fn refinement_replays_under_brush_and_reopens_without_weights() {
    let mut doc = Document::from_alpha(3, 1, vec![0, 128, 255]).unwrap();
    let photo = RgbImage::from_fn(3, 1, |x, _| {
        Rgb([[0, 0, 255], [128, 0, 127], [255, 0, 0]][x as usize])
    });
    doc.begin(2., 0., 0.5, 1., false);
    doc.finish();
    doc.refine(true, Some(vec![0, 96, 255])).unwrap();
    assert_eq!(doc.mask().as_raw(), &[0, 96, 0]);
    let refined = doc.render(&photo).unwrap();
    assert_eq!(refined[(0, 0)].0, [0, 0, 255, 0]);
    assert!(refined[(1, 0)][0] > 128);
    doc.undo();
    assert_eq!(doc.render(&photo).unwrap()[(1, 0)].0, [128, 0, 127, 128]);
    doc.redo();
    let saved = Document::reopen(3, 1, vec![0, 128, 255], doc.edits()).unwrap();
    assert_eq!(saved.render(&photo).unwrap(), refined);
    assert_eq!(saved.segmentation().as_raw(), &[0, 128, 255]);
}

#[test]
fn matte_can_travel_separately_from_edit_metadata() {
    let mut doc = Document::from_alpha(3, 1, vec![0, 128, 255]).unwrap();
    doc.refine(true, Some(vec![0, 96, 255])).unwrap();
    let mut edits = doc.edits();
    let matte = edits.take_matte().unwrap();
    assert_eq!(matte, [0, 96, 255]);
    assert!(edits.take_matte().is_none());
    let restored = Document::reopen(3, 1, vec![0, 128, 255], edits.with_matte(matte)).unwrap();
    assert_eq!(restored.mask(), doc.mask());
}
