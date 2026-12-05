use std::ops::{Add, AddAssign, Sub, SubAssign};

use crate::{Norm, Vector3};

#[derive(Copy, Clone, Debug)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Compute distance to another point
    pub fn distance_to(&self, p: Point3) -> f64 {
        let v = *self - p;
        v.length()
    }

    /// squared distance between two points
    pub fn distance_squared(&self, p: Point3) -> f64 {
        (*self - p).length_squared()
    }

    /// Utility function to determine if a point is near enough to be considered as coincident with current one
    pub fn near(&self, p: Point3) -> bool {
        self.distance_to(p) < f64::EPSILON
    }
}

impl Default for Point3 {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

// MATHEMATICAL OPERATIONS IMPLEMENTATION

impl AddAssign<Vector3> for Point3 {
    #[inline]
    fn add_assign(&mut self, rhs: Vector3) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Add<Vector3> for Point3 {
    type Output = Point3;

    #[inline]
    fn add(self, rhs: Vector3) -> Self::Output {
        let mut copy = self;
        copy += rhs;
        copy
    }
}

impl SubAssign<Vector3> for Point3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Vector3) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Sub<Vector3> for Point3 {
    type Output = Point3;

    #[inline]
    fn sub(self, rhs: Vector3) -> Self::Output {
        let mut copy = self;
        copy -= rhs;
        copy
    }
}

impl Sub<Point3> for Point3 {
    type Output = Vector3;

    #[inline]
    fn sub(self, rhs: Point3) -> Self::Output {
        Vector3::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_add_vector_to_point() {
        let p = Point3::new(1., 2., 3.);
        let v = Vector3::new(2., 3., 4.);
        let result = p + v;

        assert_eq!(result.x, 3.);
        assert_eq!(result.y, 5.);
        assert_eq!(result.z, 7.);
    }

    #[test]
    fn test_sub_vector_to_point() {
        let p = Point3::new(1., 2., 3.);
        let v = Vector3::new(2., 3., 4.);
        let result = p - v;

        assert_eq!(result.x, -1.);
        assert_eq!(result.y, -1.);
        assert_eq!(result.z, -1.);
    }

    #[test]
    fn test_distance_to_point() {
        let p1 = Point3::new(1., 2., 3.);
        let p2 = Point3::new(2., 3., 4.);
        let result = p1.distance_to(p2);

        assert!((result - 1.7320508075688772).abs() <= f64::EPSILON);
    }

    #[test]
    fn test_near() {
        let p1 = Point3::new(1., 2., 3.);
        let p2 = Point3::new(1., 2., 3.00000000000000000000000000001);

        assert!(p1.near(p2));
    }

    #[test]
    fn test_distance_squared() {
        let p1 = Point3::new(2., 4., 1.);
        let p2 = Point3::new(3., 5., 2.);
        let result = p1.distance_squared(p2);

        assert_eq!(result, 3.);
    }
}
