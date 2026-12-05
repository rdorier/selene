use math::Point3;

pub trait RayBehavior {
    /// Compute position of ray at a certain time
    fn at_time(&self, t: f64) -> Point3;
}
