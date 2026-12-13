use weedout::window_frame::workspace_rect;

#[test]
fn signed_workspace_offsets_survive_a_secondary_display_scale_change() {
    // A left/top taskbar can put workspace coordinates before the monitor origin.
    assert_eq!(
        workspace_rect((-1920, -1080), (-16.0, -8.0), 1.5, (975, 602)),
        Some([-1944, -1092, -969, -490])
    );
}

#[test]
fn corrupt_offsets_cannot_produce_a_collapsed_or_overflowing_win32_frame() {
    for offset in [1e200, -1e200, 2_147_483_600.0] {
        assert_eq!(workspace_rect((0, 0), (offset, 0.0), 1.0, (960, 640)), None);
    }
}
