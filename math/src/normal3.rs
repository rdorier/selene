use std::ops::{Div, DivAssign, Mul, MulAssign, Neg};

use crate::{Error, Norm, Normalizable, Unit, Vector3};

/// Normal defines a vector perpendicular to surface at a particular position.
/// Even though normals are similar to vectors, we have decided to separate their implementation from vector
/// because their relation to surface implies different behavior in certain situations, particularly with transformations
/// (e.g. when scalling a circle to have half its height normal can't just be scaled by 0,5 or it won't be perpendicular to the new surface)
#[derive(Copy, Clone, Debug)]
pub struct Normal3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Normal3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn from_vector(v: Vector3) -> Self {
        Self {
            x: v.x,
            y: v.y,
            z: v.z,
        }
    }

    pub fn dot(&self, rhs: &Vector3) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    /// Flip a surface normal so it goes in same direction as a given vector, for example a ray leaving the surface.
    pub fn face_forward(self, v: &Vector3) -> Self {
        let test = self.dot(v);
        println!("Dot : {:?}", test);
        if self.dot(v) < 0. { -self } else { self }
    }
}

impl Norm for Normal3 {
    fn length_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    fn l1_norm(&self) -> f64 {
        self.x.abs() + self.y.abs() + self.z.abs()
    }
}

impl Normalizable for Normal3 {
    type Output = Normal3;

    fn normalize(&self) -> Result<Unit<Self::Output>, Error> {
        if self.length() <= f64::EPSILON {
            return Err(Error::NormsEqualsZero);
        }
        let mut normalized = *self;
        let norm = normalized.length();
        normalized /= norm;

        Unit::try_new(normalized)
    }
}

// MATHEMATICAL OPERATIONS IMPLEMENTATION

impl MulAssign<f64> for Normal3 {
    #[inline]
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Mul<f64> for Normal3 {
    type Output = Normal3;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy *= rhs;
        copy
    }
}

impl Mul<f64> for Unit<Normal3> {
    type Output = Normal3;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = *self;
        copy *= rhs;
        copy
    }
}

impl DivAssign<f64> for Normal3 {
    #[inline]
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl Div<f64> for Normal3 {
    type Output = Normal3;

    #[inline]
    fn div(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy /= rhs;
        copy
    }
}

impl Neg for Normal3 {
    type Output = Normal3;

    #[inline]
    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mul() {
        let normal = Normal3::new(1., 2., 3.);
        let result = normal * 2.0;

        assert_eq!(result.x, 2.);
        assert_eq!(result.y, 4.);
        assert_eq!(result.z, 6.);
    }

    #[test]
    fn test_div() {
        let normal = Normal3::new(1., 2., 3.);
        let result = normal / 2.0;

        assert_eq!(result.x, 0.5);
        assert_eq!(result.y, 1.);
        assert_eq!(result.z, 1.5);
    }

    #[test]
    fn test_neg() {
        let normal = Normal3::new(1., 2., 3.);
        let neg = -normal;

        assert_eq!(neg.x, -1.);
        assert_eq!(neg.y, -2.);
        assert_eq!(neg.z, -3.);
    }

    #[test]
    fn test_length() {
        let normal = Normal3::new(3., 4., 0.);

        assert_eq!(normal.length(), 5.);
    }

    #[test]
    fn test_l1_norm() {
        let normal = Normal3::new(3., -4., 2.);

        assert_eq!(normal.l1_norm(), 9.);
    }

    #[test]
    fn test_normalize() {
        let normal = Normal3::new(3., 4., 0.);
        let normalized = normal.normalize().unwrap();

        assert_eq!(normalized.length(), 1.);
        assert_eq!(normalized.x, 3. / 5.);
        assert_eq!(normalized.y, 4. / 5.);
        assert_eq!(normalized.z, 0.);
    }

    #[test]
    fn test_normalize_should_failed() {
        let normal = Normal3::new(0., 0., 0.);
        let result = normal.normalize();

        assert!(matches!(result, Err(Error::NormsEqualsZero)));
    }

    #[test]
    fn test_dot_product() {
        let normal = Normal3::new(-5., -3., 4.);
        let v2 = Vector3::new(6., -2., 1.);

        assert_eq!(normal.dot(&v2), -20.);
    }

    #[test]
    fn test_face_forward() {
        let normal = Normal3::new(-5., -3., -4.);
        let v = Vector3::new(6., 2., 1.);
        let flipped_normal = normal.face_forward(&v);

        // flip normal when vector does not go on same direction
        assert_eq!(flipped_normal.x, 5.);
        assert_eq!(flipped_normal.y, 3.);
        assert_eq!(flipped_normal.z, 4.);

        // do not flip normal when vector goes on same direction
        let not_flipped_normal = normal.face_forward(&v);

        assert_eq!(not_flipped_normal.x, 5.);
        assert_eq!(not_flipped_normal.y, 3.);
        assert_eq!(not_flipped_normal.z, 4.);
    }
}
