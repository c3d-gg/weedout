/// Convert logical offsets to a physical workspace rectangle before Windows
/// applies taskbar insets. The caller supplies the size fitted to the work area.
pub fn workspace_rect(
    origin: (i32, i32),
    offset: (f64, f64),
    scale: f64,
    size: (i32, i32),
) -> Option<[i32; 4]> {
    let axis = |base: i32, logical: f64, length: i32| {
        let start = f64::from(base) + (logical * scale).round();
        if length <= 0 || !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&start) {
            return None;
        }
        let start = start as i32;
        Some((start, start.checked_add(length)?))
    };
    let (left, right) = axis(origin.0, offset.0, size.0)?;
    let (top, bottom) = axis(origin.1, offset.1, size.1)?;
    Some([left, top, right, bottom])
}
