use weedout_preview::preview_size;

#[test]
fn bounds_the_long_edge_without_enlarging_small_photos() {
    assert_eq!(preview_size(4000, 3000, 1024), (1024, 768));
    assert_eq!(preview_size(120, 160, 1024), (120, 160));
}
