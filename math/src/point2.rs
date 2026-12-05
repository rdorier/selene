use std::ops::{Add, AddAssign, Sub, SubAssign};

use crate::{Norm, Vector2};

#[derive(Copy, Clone, Debug)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

impl Point2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Compute distance to another point
    pub fn distance_to(&self, p: Point2) -> f64 {
        let v = *self - p;
        v.length()
    }

    /// Utility function to determine if a point is near enough to be considered as coincident with current one
    pub fn near(&self, p: Point2) -> bool {
        self.distance_to(p) < f64::EPSILON
    }
}

impl Default for Point2 {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

// MATHEMATICAL OPERATIONS IMPLEMENTATION

impl AddAssign<Vector2> for Point2 {
    #[inline]
    fn add_assign(&mut self, rhs: Vector2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add<Vector2> for Point2 {
    type Output = Point2;

    #[inline]
    fn add(self, rhs: Vector2) -> Self::Output {
        let mut copy = self;
        copy += rhs;
        copy
    }
}

impl SubAssign<Vector2> for Point2 {
    #[inline]
    fn sub_assign(&mut self, rhs: Vector2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Sub<Vector2> for Point2 {
    type Output = Point2;

    #[inline]
    fn sub(self, rhs: Vector2) -> Self::Output {
        let mut copy = self;
        copy -= rhs;
        copy
    }
}

impl Sub<Point2> for Point2 {
    type Output = Vector2;

    #[inline]
    fn sub(self, rhs: Point2) -> Self::Output {
        Vector2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_vector_to_point() {
        let p = Point2::new(1., 2.);
        let v = Vector2::new(2., 3.);
        let result = p + v;

        assert_eq!(result.x, 3.);
        assert_eq!(result.y, 5.);
    }

    #[test]
    fn test_sub_vector_to_point() {
        let p = Point2::new(1., 2.);
        let v = Vector2::new(2., 3.);
        let result = p - v;

        assert_eq!(result.x, -1.);
        assert_eq!(result.y, -1.);
    }

    #[test]
    fn test_distance_to_point() {
        let p1 = Point2::new(0., 0.);
        let p2 = Point2::new(3., 4.);
        let result = p1.distance_to(p2);

        assert!((result - 5.).abs() <= f64::EPSILON);
    }

    #[test]
    fn test_near() {
        let p1 = Point2::new(1., 3.);
        let p2 = Point2::new(1., 3.00000000000000000000000000001);

        assert!(p1.near(p2));
    }
}
