use math::{Point3, Vector3};

use crate::{Medium, RayBehavior};

/// Semi-infinite line representing a light ray
pub struct Ray {
    /// source of the ray
    pub source: Point3,
    /// direction the ray goes through time
    pub direction: Vector3,
    pub time: f64,
    pub medium: Option<Medium>,
}

impl Ray {
    pub fn new(
        source: Point3,
        direction: Vector3,
        time: Option<f64>,
        medium: Option<Medium>,
    ) -> Self {
        let time_value = time.unwrap_or(0.0);
        Self {
            source,
            direction,
            time: time_value,
            medium,
        }
    }
}

impl RayBehavior for Ray {
    fn at_time(&self, t: f64) -> Point3 {
        self.source + self.direction * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_at_time() {
        let ray = Ray::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
        );
        let ray_pos = ray.at_time(2.);

        assert_eq!(ray_pos.x, 5.);
        assert_eq!(ray_pos.y, 9.);
        assert_eq!(ray_pos.z, -2.);
    }
}
