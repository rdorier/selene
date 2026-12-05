use std::ops::{Div, DivAssign, Mul, MulAssign, Neg};

use crate::{Error, Norm, Normalizable, Unit, Vector2};

/// Normal defines a vector perpendicular to surface at a particular position.
/// Even though normals are similar to vectors, we have decided to separate their implementation from vector
/// because their relation to surface implies different behavior in certain situations, particularly with transformations
/// (e.g. when scalling a circle to have half its height normal can't just be scaled by 0,5 or it won't be perpendicular to the new surface)
#[derive(Copy, Clone, Debug)]
pub struct Normal2 {
    pub x: f64,
    pub y: f64,
}

impl Normal2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn from_vector(v: Vector2) -> Self {
        Self { x: v.x, y: v.y }
    }

    pub fn dot(&self, rhs: &Vector2) -> f64 {
        self.x * rhs.x + self.y * rhs.y
    }

    /// Flip a surface normal so it goes in same direction as a given vector, for example a ray leaving the surface.
    pub fn face_forward(self, v: &Vector2) -> Self {
        if self.dot(v) < 0. { -self } else { self }
    }
}

impl Norm for Normal2 {
    fn length_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    fn l1_norm(&self) -> f64 {
        self.x.abs() + self.y.abs()
    }
}

impl Normalizable for Normal2 {
    type Output = Normal2;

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

impl MulAssign<f64> for Normal2 {
    #[inline]
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul<f64> for Normal2 {
    type Output = Normal2;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy *= rhs;
        copy
    }
}

impl Mul<f64> for Unit<Normal2> {
    type Output = Normal2;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = *self;
        copy *= rhs;
        copy
    }
}

impl DivAssign<f64> for Normal2 {
    #[inline]
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Div<f64> for Normal2 {
    type Output = Normal2;

    #[inline]
    fn div(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy /= rhs;
        copy
    }
}

impl Neg for Normal2 {
    type Output = Normal2;

    #[inline]
    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mul() {
        let normal = Normal2::new(1., 2.);
        let result = normal * 2.0;

        assert_eq!(result.x, 2.);
        assert_eq!(result.y, 4.);
    }

    #[test]
    fn test_div() {
        let normal = Normal2::new(1., 2.);
        let result = normal / 2.0;

        assert_eq!(result.x, 0.5);
        assert_eq!(result.y, 1.);
    }

    #[test]
    fn test_neg() {
        let normal = Normal2::new(1., 2.);
        let neg = -normal;

        assert_eq!(neg.x, -1.);
        assert_eq!(neg.y, -2.);
    }

    #[test]
    fn test_length() {
        let normal = Normal2::new(3., 4.);

        assert_eq!(normal.length(), 5.);
    }

    #[test]
    fn test_l1_norm() {
        let normal = Normal2::new(3., -4.);

        assert_eq!(normal.l1_norm(), 7.);
    }

    #[test]
    fn test_normalize() {
        let normal = Normal2::new(3., 4.);
        let normalized = normal.normalize().unwrap();

        assert_eq!(normalized.length(), 1.);
        assert_eq!(normalized.x, 3. / 5.);
        assert_eq!(normalized.y, 4. / 5.);
    }

    #[test]
    fn test_normalize_should_failed() {
        let normal = Normal2::new(0., 0.);
        let result = normal.normalize();

        assert!(matches!(result, Err(Error::NormsEqualsZero)));
    }

    #[test]
    fn test_dot_product() {
        let normal = Normal2::new(-5., -3.);
        let v2 = Vector2::new(6., -2.);

        assert_eq!(normal.dot(&v2), -24.);
    }

    #[test]
    fn test_face_forward() {
        let normal = Normal2::new(-5., -3.);
        let v = Vector2::new(6., 2.);
        let flipped_normal = normal.face_forward(&v);

        // flip normal when vector does not go on same direction
        assert_eq!(flipped_normal.x, 5.);
        assert_eq!(flipped_normal.y, 3.);

        // do not flip normal when vector goes on same direction
        let not_flipped_normal = normal.face_forward(&v);

        assert_eq!(not_flipped_normal.x, 5.);
        assert_eq!(not_flipped_normal.y, 3.);
    }
}
