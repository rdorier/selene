use std::{
    f64::consts::PI,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use crate::{Angle, Error, Norm, Normalizable, Unit, safe_asin};

/// Representation of a vector in 3-dimensional space
#[derive(Copy, Clone, Debug)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Generate a unit vector on x-axis
    pub fn unit_x() -> Unit<Self> {
        let x_vector = Vector3::new(1., 0., 0.);
        Unit::try_new(x_vector).unwrap()
    }

    /// Generate a unit vector on y-axis
    pub fn unit_y() -> Unit<Self> {
        let y_vector = Vector3::new(0., 1., 0.);
        Unit::try_new(y_vector).unwrap()
    }

    /// Generate a unit vector on z-axis
    pub fn unit_z() -> Unit<Self> {
        let z_vector = Vector3::new(0., 0., 1.);
        Unit::try_new(z_vector).unwrap()
    }

    pub fn dot(&self, rhs: &Vector3) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    pub fn angle_between(&self, rhs: &Vector3) -> Angle {
        if self.length() <= f64::EPSILON || rhs.length() <= f64::EPSILON {
            return Angle::Radian(0.);
        }

        if self.dot(rhs) < 0. {
            let sum = self.normalize().unwrap() + rhs.normalize().unwrap(); // SAFETY both vector has length > 0
            Angle::Radian(PI - 2. * safe_asin(sum.length() / 2.).unwrap()) // SAFETY vectors have been normalized
        } else {
            let sub = rhs.normalize().unwrap() - self.normalize().unwrap(); // SAFETY both vector has length > 0
            Angle::Radian(2. * safe_asin(sub.length() / 2.).unwrap()) // SAFETY vectors have been normalized
        }
    }

    /// Compute cross product of current vector with another one.
    pub fn cross(&self, rhs: &Vector3) -> Vector3 {
        // In pbr book, they use difference of product method to compute it in order to avoid catastrophic cancellation due
        // to rounding error. This won't be an issue with f64 value, but maybe a performance improvement will be to use f32
        // for GPU for internal calcul where precision allow it (so not for raycasting). If it is the case in future, maybe it worth
        // having a look at this : https://pbr-book.org/4ed/Geometry_and_Transformations/Vectors#fig:gs-orthogonal-projection
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    /// Gram-Schmidt process transforms a set of non-orthogonal vectors that form a basis into orthogonal vectors that span the same basis.
    /// It expects the second vector to be normalized
    pub fn gram_schmidt(&self, w: &Unit<Vector3>) -> Vector3 {
        *self - (*w * self.dot(w))
    }

    /// Check if vector is colinear to given vector.
    pub fn colinear_to(&self, rhs: &Vector3) -> bool {
        let cross_product = self.cross(rhs);
        cross_product.length() < f64::EPSILON
    }
}

impl Default for Vector3 {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

impl Norm for Vector3 {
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

impl Normalizable for Vector3 {
    type Output = Vector3;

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

impl AddAssign<f64> for Vector3 {
    #[inline]
    fn add_assign(&mut self, rhs: f64) {
        self.x += rhs;
        self.y += rhs;
        self.z += rhs;
    }
}

impl Add<f64> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn add(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy += rhs;
        copy
    }
}

impl AddAssign<Vector3> for Vector3 {
    #[inline]
    fn add_assign(&mut self, rhs: Vector3) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Add<Vector3> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn add(self, rhs: Vector3) -> Self::Output {
        let mut copy = self;
        copy += rhs;
        copy
    }
}

impl Add<Unit<Vector3>> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn add(self, rhs: Unit<Vector3>) -> Self::Output {
        let mut copy = self;
        copy += *rhs;
        copy
    }
}

impl Add<Unit<Vector3>> for Unit<Vector3> {
    type Output = Vector3;

    #[inline]
    fn add(self, rhs: Unit<Vector3>) -> Self::Output {
        let mut copy = *self;
        copy += *rhs;
        copy
    }
}

impl SubAssign<f64> for Vector3 {
    #[inline]
    fn sub_assign(&mut self, rhs: f64) {
        self.x -= rhs;
        self.y -= rhs;
        self.z -= rhs;
    }
}

impl Sub<f64> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn sub(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy -= rhs;
        copy
    }
}

impl SubAssign<Vector3> for Vector3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Vector3) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Sub<Vector3> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn sub(self, rhs: Vector3) -> Self::Output {
        let mut copy = self;
        copy -= rhs;
        copy
    }
}

impl Sub<Unit<Vector3>> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn sub(self, rhs: Unit<Vector3>) -> Self::Output {
        let mut copy = self;
        copy -= *rhs;
        copy
    }
}

impl Sub<Unit<Vector3>> for Unit<Vector3> {
    type Output = Vector3;

    #[inline]
    fn sub(self, rhs: Unit<Vector3>) -> Self::Output {
        let mut copy = *self;
        copy -= *rhs;
        copy
    }
}

impl MulAssign<f64> for Vector3 {
    #[inline]
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Mul<f64> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy *= rhs;
        copy
    }
}

impl Mul<f64> for Unit<Vector3> {
    type Output = Vector3;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = *self;
        copy *= rhs;
        copy
    }
}

impl DivAssign<f64> for Vector3 {
    #[inline]
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl Div<f64> for Vector3 {
    type Output = Vector3;

    #[inline]
    fn div(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy /= rhs;
        copy
    }
}

impl Neg for Vector3 {
    type Output = Vector3;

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
    fn test_add_number() {
        let v = Vector3::default();
        let result = v + 2.0;

        assert_eq!(result.x, 2.);
        assert_eq!(result.y, 2.);
        assert_eq!(result.z, 2.);
    }

    #[test]
    fn test_add_vector() {
        let v1 = Vector3::new(1., 2., 3.);
        let v2 = Vector3::new(2., 1., -2.);

        let result = v1 + v2;
        assert_eq!(result.x, 3.);
        assert_eq!(result.y, 3.);
        assert_eq!(result.z, 1.);
    }

    #[test]
    fn test_sub_number() {
        let v = Vector3::default();
        let result = v - 2.0;

        assert_eq!(result.x, -2.);
        assert_eq!(result.y, -2.);
        assert_eq!(result.z, -2.);
    }

    #[test]
    fn test_sub_vector() {
        let v1 = Vector3::new(1., 2., 3.);
        let v2 = Vector3::new(2., 1., -2.);

        let result = v1 - v2;
        assert_eq!(result.x, -1.);
        assert_eq!(result.y, 1.);
        assert_eq!(result.z, 5.);
    }

    #[test]
    fn test_mul() {
        let v = Vector3::new(1., 2., 3.);
        let result = v * 2.0;

        assert_eq!(result.x, 2.);
        assert_eq!(result.y, 4.);
        assert_eq!(result.z, 6.);
    }

    #[test]
    fn test_div() {
        let v = Vector3::new(1., 2., 3.);
        let result = v / 2.0;

        assert_eq!(result.x, 0.5);
        assert_eq!(result.y, 1.);
        assert_eq!(result.z, 1.5);
    }

    #[test]
    fn test_neg() {
        let v = Vector3::new(1., 2., 3.);
        let neg = -v;

        assert_eq!(neg.x, -1.);
        assert_eq!(neg.y, -2.);
        assert_eq!(neg.z, -3.);
    }

    #[test]
    fn test_length() {
        let v = Vector3::new(3., 4., 0.);

        assert_eq!(v.length(), 5.);
    }

    #[test]
    fn test_l1_norm() {
        let v = Vector3::new(3., -4., 2.);

        assert_eq!(v.l1_norm(), 9.);
    }

    #[test]
    fn test_normalize() {
        let v = Vector3::new(3., 4., 0.);
        let normalized = v.normalize().unwrap();

        assert_eq!(normalized.length(), 1.);
        assert_eq!(normalized.x, 3. / 5.);
        assert_eq!(normalized.y, 4. / 5.);
        assert_eq!(normalized.z, 0.);
    }

    #[test]
    fn test_normalize_should_failed() {
        let v = Vector3::default();
        let result = v.normalize();

        assert!(matches!(result, Err(Error::NormsEqualsZero)));
    }

    #[test]
    fn test_dot_product() {
        let v1 = Vector3::new(-5., -3., 4.);
        let v2 = Vector3::new(6., -2., 1.);

        assert_eq!(v1.dot(&v2), -20.);
    }

    #[test]
    fn test_angle_between() {
        let v1 = Vector3::new(1., 5., 6.);
        let v2 = Vector3::new(-3., 2., 4.);

        assert!((v1.angle_between(&v2).radian() - 0.7508880113784162).abs() <= f64::EPSILON);
    }

    #[test]
    fn test_cross_product() {
        let v1 = Vector3::new(2., 3., 4.);
        let v2 = Vector3::new(5., 6., 7.);

        let cross = v1.cross(&v2);
        assert_eq!(cross.x, -3.);
        assert_eq!(cross.y, 6.);
        assert_eq!(cross.z, -3.);
    }

    #[test]
    fn test_gram_schmidt() {
        let v1 = Vector3::new(1., -1., 1.).normalize().unwrap();
        let v2 = Vector3::new(1., 0., 1.);

        let new_v2 = v2.gram_schmidt(&v1);

        assert!((new_v2.x - 1. / 3.) <= f64::EPSILON);
        assert!((new_v2.x - 2. / 3.) <= f64::EPSILON);
        assert!((new_v2.x - 1. / 3.) <= f64::EPSILON);
    }

    #[test]
    fn test_colinear() {
        assert!(Vector3::unit_x().colinear_to(&Vector3::new(5.3, 0., 0.)));
        assert!(Vector3::new(1., 2., 3.).colinear_to(&Vector3::new(-3., -6., -9.)));
        assert!(Vector3::new(1., 2., 3.).colinear_to(&Vector3::new(0., 0., 0.)));
        assert!(!Vector3::unit_x().colinear_to(&Vector3::new(5.3, 1., 2.)));
    }
}
