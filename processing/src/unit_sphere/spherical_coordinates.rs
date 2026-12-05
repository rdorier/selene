use math::{Norm, Unit, Vector2, Vector3, safe_acos};
use std::f64::consts::PI;

pub struct SphericalCoordinates {}

impl SphericalCoordinates {
    // -------------------- Spherical parameterization using spherical coordinates (theta, phi) --------------------
    // Note : Parameterizing the sphere with spherical coordinates corresponds to the equirectangular mapping of the
    // sphere. It is not a particularly good parameterization for representing regularly sampled data on the sphere
    // due to substantial distortion at the sphere’s poles.

    /// Converts a theta and phi pair parameterization into a unit vector
    /// Note that the function is given sinus and cosinus of theta rather than theta itself. This is because sinus
    /// and cosinus of theta are often available to the caller, which is not the case for phi in general.
    pub fn spherical_direction(sin_theta: f64, cos_theta: f64, phi: f64) -> Unit<Vector3> {
        let v = Vector3::new(
            sin_theta.clamp(-1., 1.) * f64::cos(phi),
            sin_theta.clamp(-1., 1.) * f64::sin(phi),
            cos_theta.clamp(-1., 1.),
        );

        Unit::try_new(v).unwrap() // SAFETY ?
    }

    /// Get theta spherical coordinates from direction (x, y, z)
    pub fn spherical_theta(v: Unit<Vector3>) -> f64 {
        safe_acos(v.z).unwrap() // SAFETY vector is normalized
    }

    /// Get phi spherical coordinates from direction (x, y, z)
    pub fn spherical_phi(v: Unit<Vector3>) -> f64 {
        // returns an angle in [0, 2 * PI] which sometimes requires an adjustement to the value returned by atan2
        let param = v.y.atan2(v.x);
        if param < 0. { param + 2. * PI } else { param }
    }

    /// Compute cos theta value for given normalized vector
    pub fn cos_theta(w: Unit<Vector3>) -> f64 {
        w.z
    }

    /// Compute cos2 theta value for given normalized vector
    pub fn cos2_theta(w: Unit<Vector3>) -> f64 {
        w.z * w.z
    }

    /// Compute sin2 theta value for given normalized vector using trigonometric identity sin2 theto + cos2 theta = 1.
    pub fn sin2_theta(w: Unit<Vector3>) -> f64 {
        // avoid returning a negative value in the rare case that 1 - cos2_theta(w) is less than zero due to floating-point round-off error
        (1. - SphericalCoordinates::cos2_theta(w)).max(0.)
    }

    /// Compute sin theta value for given normalized vector.
    pub fn sin_theta(w: Unit<Vector3>) -> f64 {
        SphericalCoordinates::sin2_theta(w).sqrt()
    }

    /// Compute tan theta value for given normalized vector using identity tan theta = sin theta / cos theta.
    pub fn tan_theta(w: Unit<Vector3>) -> f64 {
        SphericalCoordinates::sin_theta(w) / SphericalCoordinates::cos_theta(w)
    }

    /// Compute tan theta value for given normalized vector using identity tan theta = sin theta / cos theta.
    pub fn tan2_theta(w: Unit<Vector3>) -> f64 {
        SphericalCoordinates::sin2_theta(w) / SphericalCoordinates::cos2_theta(w)
    }

    /// Compute cosinus value of Phi which is given by the relation x = r * cos phi and y = r * sin phi, with radius r = sin theta
    pub fn cos_phi(w: Unit<Vector3>) -> f64 {
        let sin_theta = SphericalCoordinates::sin_theta(w);
        if sin_theta == 0. {
            1.
        } else {
            (w.x / sin_theta).clamp(-1., 1.)
        }
    }

    /// Compute sinus value of Phi which is given by the relation x = r * cos phi and y = r * sin phi, with radius r = sin theta
    pub fn sin_phi(w: Unit<Vector3>) -> f64 {
        let sin_theta = SphericalCoordinates::sin_theta(w);
        if sin_theta == 0. {
            0.
        } else {
            (w.y / sin_theta).clamp(-1., 1.)
        }
    }

    /// Compute the cosinus of the delta angle between two vector's phi values.
    pub fn cos_delta_phi(w1: Unit<Vector3>, w2: Unit<Vector3>) -> f64 {
        // zeroing the z coordinates to get 2d vectors in the z = 0 plane and normalizing them :
        // the dot product of these two vectors gives the cosinus of the angle between them
        let w1_xy = Vector2::new(w1.x, w1.y);
        let w1_xy_len_squared = w1_xy.length_squared();
        let w2_xy = Vector2::new(w2.x, w2.y);
        let w2_xy_len_squared = w2_xy.length_squared();

        if w1_xy_len_squared == 0. || w2_xy_len_squared == 0. {
            1.
        } else {
            let cos_delta =
                (w1.x * w2.x + w1.y * w2.y) / (w1_xy_len_squared * w2_xy_len_squared).sqrt();
            cos_delta.clamp(-1., 1.)
        }
    }
}

#[cfg(test)]
mod tests {
    use math::{Normalizable, TOLERANCE};

    use super::*;

    #[test]
    fn test_spherical_direction_conversion() {
        let conversion_unit_x = SphericalCoordinates::spherical_direction(1., 0., 0.);
        assert_eq!(conversion_unit_x.x, 1.);
        assert_eq!(conversion_unit_x.y, 0.);
        assert_eq!(conversion_unit_x.z, 0.);

        let conversion_unit_z = SphericalCoordinates::spherical_direction(0., 1., 0.);
        assert_eq!(conversion_unit_z.x, 0.);
        assert_eq!(conversion_unit_z.y, 0.);
        assert_eq!(conversion_unit_z.z, 1.);

        let conversion_unit_y = SphericalCoordinates::spherical_direction(1., 0., PI / 2.);
        assert!(conversion_unit_y.x <= f64::EPSILON);
        assert!((conversion_unit_y.y - 1.) <= f64::EPSILON);
        assert!(conversion_unit_y.z <= f64::EPSILON);
    }

    #[test]
    fn test_spherical_coordinates_conversion() {
        let unit_x = Vector3::unit_x();
        assert_eq!(SphericalCoordinates::spherical_theta(unit_x), PI / 2.);
        assert_eq!(SphericalCoordinates::spherical_phi(unit_x), 0.);

        let unit_y = Vector3::unit_y();
        assert_eq!(SphericalCoordinates::spherical_theta(unit_y), PI / 2.);
        assert_eq!(SphericalCoordinates::spherical_phi(unit_y), PI / 2.);

        let unit_z = Vector3::unit_z();
        assert_eq!(SphericalCoordinates::spherical_theta(unit_z), 0.);
        assert_eq!(SphericalCoordinates::spherical_phi(unit_z), 0.);
    }

    #[test]
    fn test_spherical_coordinates_trigo_computations() {
        let w1 = Vector3::new(0.5, 0.5, 1. / 2_f64.sqrt())
            .normalize()
            .unwrap();
        assert!((SphericalCoordinates::cos_theta(w1) - 1. / 2_f64.sqrt()) <= TOLERANCE);
        assert!((SphericalCoordinates::cos2_theta(w1) - 1. / 2.) <= TOLERANCE);
        assert!((SphericalCoordinates::sin2_theta(w1) - 1. / 2.) <= TOLERANCE);
        assert!((SphericalCoordinates::sin_theta(w1) - 1. / 2_f64.sqrt()) <= TOLERANCE);
        assert!((SphericalCoordinates::tan_theta(w1) - 1.) <= TOLERANCE);
        assert!((SphericalCoordinates::tan2_theta(w1) - 1.) <= TOLERANCE);
        assert!((SphericalCoordinates::cos_phi(w1) - 1. / 2_f64.sqrt()) <= TOLERANCE);
        assert!((SphericalCoordinates::sin_phi(w1) - 1. / 2_f64.sqrt()) <= TOLERANCE);

        let w2 = Vector3::new(0., -3_f64.sqrt() / 2., -0.5)
            .normalize()
            .unwrap();
        assert!((SphericalCoordinates::cos_theta(w2) - 1. / 2.) <= TOLERANCE);
        assert!((SphericalCoordinates::cos2_theta(w2) - 1. / 4.) <= TOLERANCE);
        assert!((SphericalCoordinates::sin2_theta(w2) - 3. / 4.) <= TOLERANCE);
        assert!((SphericalCoordinates::sin_theta(w2) - 3_f64.sqrt() / 2.) <= TOLERANCE);
        assert!((SphericalCoordinates::tan_theta(w2) - (-3_f64.sqrt())) <= TOLERANCE);
        assert!((SphericalCoordinates::tan2_theta(w2) - 3.) <= TOLERANCE);
        assert!((SphericalCoordinates::cos_phi(w2)) <= TOLERANCE);
        assert!((SphericalCoordinates::sin_phi(w2) - (-1.)) <= TOLERANCE);

        assert!(SphericalCoordinates::cos_delta_phi(w1, w2) - (3. * PI / 4.).cos() <= TOLERANCE);
    }
}
