use std::{
    f64::consts::PI,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use crate::{Angle, Error, Norm, Normalizable, Unit, safe_asin};

/// Representation of a vector in 3-dimensional space
#[derive(Copy, Clone, Debug)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64,
}

impl Vector2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn dot(&self, rhs: &Vector2) -> f64 {
        self.x * rhs.x + self.y * rhs.y
    }

    pub fn angle_between(&self, rhs: &Vector2) -> Angle {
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
    pub fn cross(&self, rhs: &Vector2) -> f64 {
        self.x * rhs.y - self.y * rhs.x
    }

    /// Check if vector is colinear to given vector.
    pub fn colinear_to(&self, rhs: &Vector2) -> bool {
        self.cross(rhs) < f64::EPSILON
    }
}

impl Default for Vector2 {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

impl Norm for Vector2 {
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

impl Normalizable for Vector2 {
    type Output = Vector2;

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

impl AddAssign<f64> for Vector2 {
    #[inline]
    fn add_assign(&mut self, rhs: f64) {
        self.x += rhs;
        self.y += rhs;
    }
}

impl Add<f64> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn add(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy += rhs;
        copy
    }
}

impl AddAssign<Vector2> for Vector2 {
    #[inline]
    fn add_assign(&mut self, rhs: Vector2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add<Vector2> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn add(self, rhs: Vector2) -> Self::Output {
        let mut copy = self;
        copy += rhs;
        copy
    }
}

impl Add<Unit<Vector2>> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn add(self, rhs: Unit<Vector2>) -> Self::Output {
        let mut copy = self;
        copy += *rhs;
        copy
    }
}

impl Add<Unit<Vector2>> for Unit<Vector2> {
    type Output = Vector2;

    #[inline]
    fn add(self, rhs: Unit<Vector2>) -> Self::Output {
        let mut copy = *self;
        copy += *rhs;
        copy
    }
}

impl SubAssign<f64> for Vector2 {
    #[inline]
    fn sub_assign(&mut self, rhs: f64) {
        self.x -= rhs;
        self.y -= rhs;
    }
}

impl Sub<f64> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn sub(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy -= rhs;
        copy
    }
}

impl SubAssign<Vector2> for Vector2 {
    #[inline]
    fn sub_assign(&mut self, rhs: Vector2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Sub<Vector2> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn sub(self, rhs: Vector2) -> Self::Output {
        let mut copy = self;
        copy -= rhs;
        copy
    }
}

impl Sub<Unit<Vector2>> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn sub(self, rhs: Unit<Vector2>) -> Self::Output {
        let mut copy = self;
        copy -= *rhs;
        copy
    }
}

impl Sub<Unit<Vector2>> for Unit<Vector2> {
    type Output = Vector2;

    #[inline]
    fn sub(self, rhs: Unit<Vector2>) -> Self::Output {
        let mut copy = *self;
        copy -= *rhs;
        copy
    }
}

impl MulAssign<f64> for Vector2 {
    #[inline]
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul<f64> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy *= rhs;
        copy
    }
}

impl Mul<f64> for Unit<Vector2> {
    type Output = Vector2;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        let mut copy = *self;
        copy *= rhs;
        copy
    }
}

impl DivAssign<f64> for Vector2 {
    #[inline]
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Div<f64> for Vector2 {
    type Output = Vector2;

    #[inline]
    fn div(self, rhs: f64) -> Self::Output {
        let mut copy = self;
        copy /= rhs;
        copy
    }
}

impl Neg for Vector2 {
    type Output = Vector2;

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
    fn test_add_number() {
        let v = Vector2::default();
        let result = v + 2.0;

        assert_eq!(result.x, 2.);
        assert_eq!(result.y, 2.);
    }

    #[test]
    fn test_add_vector() {
        let v1 = Vector2::new(1., 2.);
        let v2 = Vector2::new(2., 1.);

        let result = v1 + v2;
        assert_eq!(result.x, 3.);
        assert_eq!(result.y, 3.);
    }

    #[test]
    fn test_sub_number() {
        let v = Vector2::default();
        let result = v - 2.0;

        assert_eq!(result.x, -2.);
        assert_eq!(result.y, -2.);
    }

    #[test]
    fn test_sub_vector() {
        let v1 = Vector2::new(1., 2.);
        let v2 = Vector2::new(2., 1.);

        let result = v1 - v2;
        assert_eq!(result.x, -1.);
        assert_eq!(result.y, 1.);
    }

    #[test]
    fn test_mul() {
        let v = Vector2::new(1., 2.);
        let result = v * 2.0;

        assert_eq!(result.x, 2.);
        assert_eq!(result.y, 4.);
    }

    #[test]
    fn test_div() {
        let v = Vector2::new(1., 2.);
        let result = v / 2.0;

        assert_eq!(result.x, 0.5);
        assert_eq!(result.y, 1.);
    }

    #[test]
    fn test_neg() {
        let v = Vector2::new(1., 2.);
        let neg = -v;

        assert_eq!(neg.x, -1.);
        assert_eq!(neg.y, -2.);
    }

    #[test]
    fn test_length() {
        let v = Vector2::new(3., 4.);

        assert_eq!(v.length(), 5.);
    }

    #[test]
    fn test_l1_norm() {
        let v = Vector2::new(3., -4.);

        assert_eq!(v.l1_norm(), 7.);
    }

    #[test]
    fn test_normalize() {
        let v = Vector2::new(3., 4.);
        let normalized = v.normalize().unwrap();

        assert_eq!(normalized.length(), 1.);
        assert_eq!(normalized.x, 3. / 5.);
        assert_eq!(normalized.y, 4. / 5.);
    }

    #[test]
    fn test_normalize_should_failed() {
        let v = Vector2::default();
        let result = v.normalize();

        assert!(matches!(result, Err(Error::NormsEqualsZero)));
    }

    #[test]
    fn test_dot_product() {
        let v1 = Vector2::new(-6., 8.);
        let v2 = Vector2::new(5., 12.);

        assert_eq!(v1.dot(&v2), 66.);
    }

    #[test]
    fn test_angle_between() {
        let v1 = Vector2::new(1., 5.);
        let v2 = Vector2::new(-3., 2.);

        assert!((v1.angle_between(&v2).radian() - 1.1801892830972098).abs() <= f64::EPSILON);
    }

    #[test]
    fn test_cross_product() {
        let v1 = Vector2::new(2., 1.);
        let v2 = Vector2::new(-3., 2.);

        assert_eq!(v1.cross(&v2), 7.);
    }

    #[test]
    fn test_colinear() {
        assert!(Vector2::new(1., 0.).colinear_to(&Vector2::new(5.3, 0.)));
        assert!(Vector2::new(1., 2.).colinear_to(&Vector2::new(-3., -6.)));
        assert!(Vector2::new(1., 2.).colinear_to(&Vector2::new(0., 0.)));
        assert!(!Vector2::new(1., 0.).colinear_to(&Vector2::new(5.3, 1.)));
    }
}
