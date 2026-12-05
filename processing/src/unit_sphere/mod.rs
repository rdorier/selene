mod octohedral_vector;
mod spherical_coordinates;
mod unit_square;

pub use octohedral_vector::*;
pub use spherical_coordinates::*;
pub use unit_square::*;

use math::{Point3, Vector3};

/// Spherical object with radius equals to one, usefull in rendering to process different data.
/// The UnitShphere allow usefull operations as bounding a set of directions as bounds on the unit sphere (sets of directions can be represented as areas on it).
/// 3D unit vectors can equivalently be represented as point on the unit sphere.
/// The entire sphere subtends a solid angle of 4 * PI sr (steradians), and a hemisphere is bounded to 2 * PI sr. Each octant has a PI / 2 area (The octant of a sphere
/// is a spherical triangle with three right angles [see octant of a sphere schema](https://upload.wikimedia.org/wikipedia/commons/thumb/6/6a/Triangle_trirectangle.png/250px-Triangle_trirectangle.png)).
pub struct UnitSphere(pub Point3);

impl UnitSphere {
    /// Compute area of a spherical triangle (projection of a regular triangle on the unit sphere).
    /// This implementation uses the Girard's theorem which says that a triangle's surface area A on the unit sphere is given by :
    /// A = a + b + c - PI (where a the angle at vertex a and so forth)
    ///
    /// We derive from this equation a floating-point cancellation-free efficient and accurate relationship using spherical trigonometric identities.
    /// This relationship is used for the calcul in the implementation of this function.
    ///
    /// # Arguments
    /// The three vectors arguments correspond to the spherical triangle's vertices on the unit sphere.
    ///
    /// # Returns
    /// The area, a solid angle in steradians (sr) in range [0, 4 * PI].
    pub fn spherical_triangle_area(&self, a: Vector3, b: Vector3, c: Vector3) -> f64 {
        (2. * a
            .dot(&b.cross(&c))
            .atan2(1. + a.dot(&b) + a.dot(&c) + b.dot(&c)))
        .abs()
    }

    /// Compute area of a quadrilateral projected on the unit sphere. It requires to have a, b, c and d ordered around the
    /// boundary of the spherical quadrilateral.
    /// Girard gives the following equation for it:
    /// A = a + b + c + d - 2 * PI (where a the angle at vertex a and so forth)
    ///
    /// This implementation simplify the problem by computing the area of the two triangles forming the quadrilateral :
    /// Aquad = Aabc + Aacd
    ///
    /// # Arguments
    /// The four vectors arguments correspond to the spherical polygon's vertices on the unit sphere.
    ///
    /// # Returns
    /// The area, a solid angle in steradians (sr) in range [0, 4 * PI].
    pub fn spherical_quad_area(&self, a: Vector3, b: Vector3, c: Vector3, d: Vector3) -> f64 {
        // TODO : other implementation to throw requirement of vertex ordering ?
        self.spherical_triangle_area(a, b, c) + self.spherical_triangle_area(a, c, d)
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;

    #[test]
    fn test_spherical_triangle_area() {
        // This spherical triangle covers exactly one octant (1/8e of the sphere) of the unit sphere. The unit sphere area is 4 * Pi, so one eighth is PI / 2
        assert_eq!(
            UnitSphere(Point3::default()).spherical_triangle_area(
                Vector3::new(1., 0., 0.),
                Vector3::new(0., 1., 0.),
                Vector3::new(0., 0., 1.),
            ),
            PI / 2.
        );
    }

    #[test]
    fn test_spherical_quad_area() {
        // This spherical quadirlateral covers exactly two octants (1/8e of the sphere) of the unit sphere. The unit sphere area is 4 * Pi, so two eighth is PI
        assert_eq!(
            UnitSphere(Point3::default()).spherical_quad_area(
                Vector3::new(1., 0., 0.),
                Vector3::new(0., 0., -1.),
                Vector3::new(0., 1., 0.),
                Vector3::new(0., 0., 1.),
            ),
            PI
        );
    }
}
