/// Linear interpolation between two values.
///
/// # Arguments
/// * `a` - Lower value of the range to interpolate.
/// * `b` - Upper value of the range to interpolate.
/// * `x` - Given amount of interpolation between the two value. Value defined in range [0, 1].
///   When x = 0, returned value is a, when x = 1, returned value is b.
pub fn lerp(a: f64, b: f64, x: f64) -> f64 {
    (1. - x) * a + x * b
}
