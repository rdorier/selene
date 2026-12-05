use std::f64::{EPSILON, consts::PI};

use math::{Norm, Normalizable, Point3, Unit, Vector3, safe_acos, safe_sqrt};

use crate::{BoundingBox3, Error};

/// A bounding direction that represent a cone that is parameterized by a central direction and an angular spread.
/// Usefull to bound a set of directions. For example, if a light source emits illumination in some directions
/// but not others, that information can be used to cull that light source from being included in lighting
/// calculations for points it certainly does not illuminate.
#[derive(Clone, Debug)]
pub struct DirectionCone {
    pub direction: Unit<Vector3>,
    /// Cosine of the spread angle
    pub cos_theta: f64,
}

impl DirectionCone {
    /// Create a new direction cone to bound directions.
    /// # Arguments
    /// - `direction` - A 3-dimensionnal vector representing the central direction of the cone.
    /// - `cos_theta` - Cosine of the spread angle of the cone.
    pub fn new(direction: Unit<Vector3>, cos_theta: f64) -> Self {
        Self {
            direction,
            cos_theta,
        }
    }

    /// Create a direction cone with given direction as central direction of the cone.
    /// Cosine of the spread angle used will be 1.
    pub fn from_direction(direction: Unit<Vector3>) -> Self {
        Self {
            direction,
            cos_theta: 1.,
        }
    }

    /// Convenience method providing the bound for all direction
    pub fn entire_sphere() -> Self {
        Self {
            direction: Vector3::unit_z(),
            cos_theta: -1., // a direction d is inside cone if dot(cone.direction, d) >= cone.cosTheta, and the dot product of two unit vector is always in [-1, 1]
        }
    }

    /// returns a DirectionCone that bounds the directions subtended by a given bounding box with
    /// respect to a point p
    pub fn bound_subtended_directions(bbox: &BoundingBox3, p: Point3) -> Result<Self, Error> {
        // compute bounding shpere to check if point is inside
        let sphere = bbox.bounding_sphere();
        if p.distance_to(sphere.center) < sphere.radius {
            // returns bound of all directions as point is inside the bounding sphere
            return Ok(DirectionCone::entire_sphere());
        }

        // compute central axis of the direction cone
        if sphere.center.near(p) {
            return Err(Error::NormsEqualsZero);
        };
        let direction = (sphere.center - p).normalize().unwrap(); // SAFETY center and point are no coincident

        // compute cosinus² of spread angle
        let sin2_theta_max = (sphere.radius * sphere.radius) / sphere.center.distance_squared(p);
        // use relation sin²(theta) + cos ²(theta) = 1
        let cos_theta_max = safe_sqrt(1. - sin2_theta_max)?;
        Ok(DirectionCone::new(direction, cos_theta_max))
    }

    /// Check if a given vector is inside direction cone
    pub fn inside(&self, direction: Vector3) -> Result<bool, Error> {
        // for vector to be inside direction cone, the cosine of the angle between the direction and the cone’s central
        // direction must be greater than the cosine of the cone’s spread angle
        Ok(self.direction.dot(&*direction.normalize()?) >= self.cos_theta)
    }

    /// Compute union with another direction cone, giving a new one.
    pub fn union(&self, rhs: DirectionCone) -> Result<Self, Error> {
        // TODO : check if both direction cone are empties ? PBR does this by checking costheta != INFINITY but it sounds like we shouldn't have an empty cone at all. It should be filtered during processing right ?

        let theta_a = safe_acos(self.cos_theta)?; // spread angle of lhs cone
        let theta_b = safe_acos(rhs.cos_theta)?; // spread angle of given direction cone
        let theta_d = self.direction.angle_between(&rhs.direction); // direction between the two central axis

        // handle case of one cone inside the other
        if (theta_d.radian() + theta_b).min(PI) <= theta_a {
            return Ok(self.clone());
        }

        if (theta_d.radian() + theta_a).min(PI) <= theta_b {
            return Ok(rhs.clone());
        }

        // compute new cone that bounds both
        let theta_union = (theta_a + theta_d.radian() + theta_b) / 2.; // new spread angle correspond of half of cone bounds (sum of all theta angles)
        if theta_union >= PI {
            return Ok(DirectionCone::entire_sphere());
        }

        // find the merged cone's axis
        let theta_r = theta_union - theta_a;
        // find the vector perpendicular to the cones’ direction vectors using the cross product and rotate
        // by the angle around that axis that causes it to bound both cones’ angles
        let wr = self.direction.cross(&rhs.direction);
        if wr.length_squared() < f64::EPSILON {
            return Ok(DirectionCone::entire_sphere());
        }
        // TODO : compute rotation of vector wr like this : Vector3f w = Rotate(Degrees(theta_r), wr)(a.w);
        todo!();

        Ok(DirectionCone::new(wr.normalize()?, theta_union.cos()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inside_method() {
        // spread angle of 10 degrees
        let cone = DirectionCone::new(Vector3::unit_x(), 0.9848077);

        // the angle between this two vectors is PI/2, so no inside cone
        assert!(!cone.inside(*Vector3::unit_y()).unwrap());
        // the angle between this two vectors is approximately 5°, so inside cone
        assert!(cone.inside(Vector3::new(1., 0.1, 0.)).unwrap());
    }

    #[test]
    fn test_bound_all_direction() {
        let cone = DirectionCone::entire_sphere();
        assert!(cone.inside(*Vector3::unit_x()).unwrap());
        assert!(cone.inside(*Vector3::unit_y()).unwrap());
        assert!(cone.inside(*Vector3::unit_z()).unwrap());
        assert!(cone.inside(Vector3::new(2., 1., 3.)).unwrap());
        assert!(cone.inside(Vector3::new(2.1, 1.3, 0.)).unwrap());
        assert!(cone.inside(Vector3::new(0., 0.3, 5.6)).unwrap());
        assert!(cone.inside(Vector3::new(2.1, 0., 0.2)).unwrap());
    }
}
