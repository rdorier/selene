use math::{Point3, Vector3};

use crate::{Medium, Ray, RayBehavior};

/// Semi-infinite line representing a light ray and containing two auxiliary rays.
/// These extra rays represent camera rays offset by one sample in the x and y direction from the main ray on the film plane.
/// It is mainly used in anti-aliasing process to estimate an area to average over.
pub struct RayDifferential {
    /// source of the ray
    pub source: Point3,
    /// direction the ray goes through time
    pub direction: Vector3,
    pub time: f64,
    pub medium: Option<Medium>,
    /// ray origin on x-axis
    rx_origin: Option<Point3>,
    /// ray origin on y-axis
    ry_origin: Option<Point3>,
    /// ray direction offset on x-axis
    rx_direction: Option<Vector3>,
    /// ray direction offset on y-axis
    ry_direction: Option<Vector3>,
}

impl RayDifferential {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source: Point3,
        direction: Vector3,
        time: Option<f64>,
        medium: Option<Medium>,
        rx_origin: Option<Point3>,
        ry_origin: Option<Point3>,
        rx_direction: Option<Vector3>,
        ry_direction: Option<Vector3>,
    ) -> Self {
        let time_value = time.unwrap_or(0.0);
        Self {
            source,
            direction,
            time: time_value,
            medium,
            rx_origin,
            ry_origin,
            rx_direction,
            ry_direction,
        }
    }

    /// Create a RayDifferential from a given Ray object
    pub fn from(ray: Ray) -> Self {
        Self {
            source: ray.source,
            direction: ray.direction,
            time: ray.time,
            medium: ray.medium,
            rx_origin: None,
            ry_origin: None,
            rx_direction: None,
            ry_direction: None,
        }
    }

    /// Check if differentials data are available and may be accessed
    pub fn has_differentials(&self) -> bool {
        matches!(
            (
                self.rx_origin,
                self.ry_origin,
                self.rx_direction,
                self.ry_direction,
            ),
            (Some(_), Some(_), Some(_), Some(_))
        )
    }

    /// Scale differentials when samples are updated to change differentials accordingly.
    /// For example, Integrators usually generate multiple camera rays per pixel, in which
    /// case the actual distance between samples is lower and the differentials should be updated accordingly
    pub fn scale_differentials(&mut self, coef: f64) {
        if self.has_differentials() {
            self.rx_origin = Some(self.source + (self.rx_origin.unwrap() - self.source) * coef);
            self.ry_origin = Some(self.source + (self.ry_origin.unwrap() - self.source) * coef);

            self.rx_direction =
                Some(self.direction + (self.rx_direction.unwrap() - self.direction) * coef);
            self.ry_direction =
                Some(self.direction + (self.ry_direction.unwrap() - self.direction) * coef);
        }
    }
}

impl RayBehavior for RayDifferential {
    fn at_time(&self, t: f64) -> Point3 {
        self.source + self.direction * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_at_time() {
        let ray = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            None,
            None,
            None,
            None,
        );
        let ray_pos = ray.at_time(2.);

        assert_eq!(ray_pos.x, 5.);
        assert_eq!(ray_pos.y, 9.);
        assert_eq!(ray_pos.z, -2.);
    }

    #[test]
    fn test_has_differentials() {
        // check that has differential returns false when no differentials available
        let ray = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            None,
            None,
            None,
            None,
        );

        assert!(!ray.has_differentials());

        // check that has differential returns true when all differentials available
        let ray2 = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            Some(Point3::default()),
            Some(Point3::default()),
            Some(Vector3::default()),
            Some(Vector3::default()),
        );

        assert!(ray2.has_differentials());

        // check that has differential returns false when when at least one differential missing
        let mut ray3 = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            Some(Point3::default()),
            Some(Point3::default()),
            Some(Vector3::default()),
            None,
        );

        assert!(!ray3.has_differentials());

        ray3 = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            Some(Point3::default()),
            Some(Point3::default()),
            None,
            Some(Vector3::default()),
        );

        assert!(!ray3.has_differentials());

        ray3 = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            Some(Point3::default()),
            None,
            Some(Vector3::default()),
            Some(Vector3::default()),
        );

        assert!(!ray3.has_differentials());

        ray3 = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            None,
            Some(Point3::default()),
            Some(Vector3::default()),
            Some(Vector3::default()),
        );

        assert!(!ray3.has_differentials());
    }

    #[test]
    fn test_scale_differentials() {
        let mut ray = RayDifferential::new(
            Point3::new(1., 2., 0.),
            Vector3::new(2., 3.5, -1.),
            None,
            None,
            Some(Point3::new(2., 0., 0.)),
            Some(Point3::new(0., 1., 0.)),
            Some(Vector3::new(1., 0., 0.)),
            Some(Vector3::new(0., 1., 0.5)),
        );

        ray.scale_differentials(0.5);

        let rx_origin = ray.rx_origin.unwrap();
        let ry_origin = ray.ry_origin.unwrap();
        let rx_direction = ray.rx_direction.unwrap();
        let ry_direction = ray.ry_direction.unwrap();

        assert_eq!(rx_origin.x, 1.5);
        assert_eq!(rx_origin.y, 1.);
        assert_eq!(rx_origin.z, 0.);

        assert_eq!(ry_origin.x, 0.5);
        assert_eq!(ry_origin.y, 1.5);
        assert_eq!(ry_origin.z, 0.);

        assert_eq!(rx_direction.x, 1.5);
        assert_eq!(rx_direction.y, 3.5 / 2.);
        assert_eq!(rx_direction.z, -0.5);

        assert_eq!(ry_direction.x, 1.);
        assert_eq!(ry_direction.y, 2.25);
        assert_eq!(ry_direction.z, -0.25);
    }
}
