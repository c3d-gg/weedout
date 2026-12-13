/// Fit positive image dimensions inside a positive pixel limit without upscaling.
pub fn preview_size(width: u32, height: u32, limit: u32) -> (u32, u32) {
    let longest = width.max(height);
    if longest <= limit {
        return (width, height);
    }
    let scale = |edge: u32| (u64::from(edge) * u64::from(limit) / u64::from(longest)).max(1) as u32;
    (scale(width), scale(height))
}
