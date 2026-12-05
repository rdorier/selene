use std::ops::Index;

use math::{Axis, Point2, Point3, Vector2, Vector3, lerp};

use crate::{BoundingSphere3, Error};

/// Defines 2-dimensionnal Axis-aligned Bounding box
pub struct BoundingBox2 {
    pub min: Point2,
    pub max: Point2,
}

impl BoundingBox2 {
    pub fn try_new(min: Point2, max: Point2) -> Result<Self, Error> {
        if min.x >= max.x || min.y >= max.y {
            return Err(Error::DegeneratedBoundaries);
        }

        Ok(Self { min, max })
    }

    /// Get corner point of the bounding box by index.
    pub fn corner(&self, corner: usize) -> Point2 {
        // This performs bitwise AND test to determine coordinates of the point
        // For example, if corner == 1, then binary  is 01
        // bit 0 is set -> use max.x
        // bit 1 is not set -> use min.y
        let x = if corner & 1 != 0 {
            self.max.x
        } else {
            self.min.x
        };
        let y = if corner & 2 != 0 {
            self.max.y
        } else {
            self.min.y
        };

        Point2::new(x, y)
    }

    // Compute a new bounding box that encompasses given point
    pub fn union_with_point(&self, p: Point2) -> Self {
        let min = Point2::new(self.min.x.min(p.x), self.min.y.min(p.y));
        let max = Point2::new(self.max.x.max(p.x), self.max.y.max(p.y));

        Self { min, max }
    }

    /// Compute a new bounding box that encompasses another one
    pub fn union(&self, bbox: BoundingBox2) -> Self {
        let min = Point2::new(self.min.x.min(bbox.min.x), self.min.y.min(bbox.min.y));
        let max = Point2::new(self.max.x.max(bbox.max.x), self.max.y.max(bbox.max.y));

        Self { min, max }
    }

    /// Compute a new bounding box intersecting another one
    pub fn intersect(&self, bbox: BoundingBox2) -> Self {
        let min = Point2::new(self.min.x.max(bbox.min.x), self.min.y.max(bbox.min.y));
        let max = Point2::new(self.max.x.min(bbox.max.x), self.max.y.min(bbox.max.y));

        Self { min, max }
    }

    /// Determine whether the two bounding boxes overlap
    pub fn overlaps(&self, bbox: BoundingBox2) -> bool {
        let overlap_x = (self.max.x >= bbox.min.x) && (self.min.x <= bbox.max.x);
        let overlap_y = (self.max.y >= bbox.min.y) && (self.min.y <= bbox.max.y);

        overlap_x && overlap_y
    }

    /// Determine if point is inside a bounding box.
    pub fn inside(&self, p: Point2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    /// Determine if point is inside a bounding box.
    /// This variant of inside function does not consider points on the upper boundary to be inside the box.
    pub fn inside_exclusive(&self, p: Point2) -> bool {
        p.x >= self.min.x && p.x < self.max.x && p.y >= self.min.y && p.y < self.max.y
    }

    /// Returns the squared distance from a point to the bounding box or zero if the point is inside it.
    fn distance_squared(&self, p: Point2) -> f64 {
        let dx = (self.min.x - p.x).max(p.x - self.max.x).max(0.);
        let dy = (self.min.y - p.y).max(p.y - self.max.y).max(0.);

        dx * dx + dy * dy
    }

    /// Returns the distance from a point to the bounding box or zero if the point is inside it.
    pub fn distance(&self, p: Point2) -> f64 {
        self.distance_squared(p).sqrt()
    }

    /// Expand bounding box by a given amount in all dimensions
    pub fn expand(&mut self, delta: f64) {
        let expansion = Vector2::new(delta, delta);
        self.min -= expansion;
        self.max += expansion;
    }

    /// Give the vector along the box diagonal from the minimum point to the maximum point
    pub fn diagonal(&self) -> Vector2 {
        self.max - self.min
    }

    /// Compute area of the bounding box
    pub fn area(&self) -> f64 {
        let diagonal = self.diagonal();
        diagonal.x * diagonal.y
    }

    /// Returns the index of which of the three axes is longest. This is
    /// usefull, for example, when deciding which axis to subdivide when building some of the ray-intersection
    /// acceleration structures
    pub fn max_dimension(&self) -> Axis {
        let diagonal = self.diagonal();

        if diagonal.x > diagonal.y {
            Axis::X
        } else {
            Axis::Y
        }
    }

    /// Linearly interpolates between the corners of the box by given amount in each dimension.
    ///
    /// # Arguments
    /// * `x_amount` - Amount of interpolation desired on x-axis.
    /// * `y_amount` - Amount of interpolation desired on y-axis.
    ///
    /// # Returns
    /// * A point inside the bounding box
    pub fn lerp(&self, x_amount: f64, y_amount: f64) -> Point2 {
        Point2::new(
            lerp(self.min.x, self.max.x, x_amount),
            lerp(self.min.y, self.max.y, y_amount),
        )
    }

    /// Converts a point into normalized box coordinates.
    /// It is the inverse of lerp function. In other words :
    /// Offset(min)  -> 0
    /// Offset(max)  -> 1
    /// Offset(center) -> 0.5
    ///
    /// # Examples
    ///
    /// ```
    /// use math::Point2;
    /// use processing::BoundingBox2;
    ///
    /// let min = Point2::new(0., -1.);
    /// let max = Point2::new(4., 5.);
    /// let bbox = BoundingBox2::try_new(min, max).unwrap();
    ///
    /// let min_offset = bbox.offset(min);
    /// assert_eq!(min_offset.x, 0.);
    /// assert_eq!(min_offset.y, 0.);
    ///
    /// let max_offset = bbox.offset(max);
    /// assert_eq!(max_offset.x, 1.);
    /// assert_eq!(max_offset.y, 1.);
    ///
    /// let center_offset = bbox.offset(Point2::new(2., 2.));
    /// assert_eq!(center_offset.x, 0.5);
    /// assert_eq!(center_offset.y, 0.5);
    /// ```
    pub fn offset(&self, p: Point2) -> Vector2 {
        let from_min_corner = p - self.min;

        Vector2::new(
            from_min_corner.x / (self.max.x - self.min.x),
            from_min_corner.y / (self.max.y - self.min.y),
        )
    }

    /// Tells if a bounding box is empty
    pub fn is_empty(&self) -> bool {
        self.min.near(self.max)
    }
}

impl Default for BoundingBox2 {
    /// Creates a infinite bounding box
    fn default() -> Self {
        let min_value = f64::MIN;
        let max_value = f64::MAX;

        let min = Point2::new(min_value, min_value);
        let max = Point2::new(max_value, max_value);

        Self { min, max }
    }
}

impl Index<usize> for BoundingBox2 {
    type Output = Point2;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.min,
            1 => &self.max,
            _ => panic!("BoundingBox2 index must be 0 or 1"),
        }
    }
}

/// Defines 3-dimensionnal Axis-aligned Bounding box
#[derive(Clone, Copy, Debug)]
pub struct BoundingBox3 {
    pub min: Point3,
    pub max: Point3,
}

impl BoundingBox3 {
    pub fn try_new(min: Point3, max: Point3) -> Result<Self, Error> {
        if min.x >= max.x || min.y >= max.y || min.z >= max.z {
            return Err(Error::DegeneratedBoundaries);
        }

        Ok(Self { min, max })
    }

    /// Get corner point of the bounding box by index.
    pub fn corner(&self, corner: usize) -> Point3 {
        // This performs bitwise AND test to determine coordinates of the point
        // For example, if corner == 5, then binary 5 is 101
        // bit 0 is set -> use max.x
        // bit 1 is not set -> use min.y
        // bit 2 is set -> use max.z
        let x = if corner & 1 != 0 {
            self.max.x
        } else {
            self.min.x
        };
        let y = if corner & 2 != 0 {
            self.max.y
        } else {
            self.min.y
        };
        let z = if corner & 4 != 0 {
            self.max.z
        } else {
            self.min.z
        };

        Point3::new(x, y, z)
    }

    /// Compute a new bounding box that encompasses given point
    pub fn union_with_point(&self, p: Point3) -> Self {
        let min = Point3::new(
            self.min.x.min(p.x),
            self.min.y.min(p.y),
            self.min.z.min(p.z),
        );

        let max = Point3::new(
            self.max.x.max(p.x),
            self.max.y.max(p.y),
            self.max.z.max(p.z),
        );

        Self { min, max }
    }

    /// Compute a new bounding box that encompasses another one
    pub fn union(&self, bbox: BoundingBox3) -> Self {
        let min = Point3::new(
            self.min.x.min(bbox.min.x),
            self.min.y.min(bbox.min.y),
            self.min.z.min(bbox.min.z),
        );

        let max = Point3::new(
            self.max.x.max(bbox.max.x),
            self.max.y.max(bbox.max.y),
            self.max.z.max(bbox.max.z),
        );

        Self { min, max }
    }

    /// Compute a new bounding box intersecting another one
    pub fn intersect(&self, bbox: BoundingBox3) -> Self {
        let min = Point3::new(
            self.min.x.max(bbox.min.x),
            self.min.y.max(bbox.min.y),
            self.min.z.max(bbox.min.z),
        );

        let max = Point3::new(
            self.max.x.min(bbox.max.x),
            self.max.y.min(bbox.max.y),
            self.max.z.min(bbox.max.z),
        );

        Self { min, max }
    }

    /// Determine whether the two bounding boxes overlap
    pub fn overlaps(&self, bbox: BoundingBox3) -> bool {
        let overlap_x = (self.max.x >= bbox.min.x) && (self.min.x <= bbox.max.x);
        let overlap_y = (self.max.y >= bbox.min.y) && (self.min.y <= bbox.max.y);
        let overlap_z = (self.max.z >= bbox.min.z) && (self.min.z <= bbox.max.z);

        overlap_x && overlap_y && overlap_z
    }

    /// Determine if point is inside a bounding box.
    pub fn inside(&self, p: Point3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }

    /// Determine if point is inside a bounding box.
    /// This variant of inside function does not consider points on the upper boundary to be inside the box.
    pub fn inside_exclusive(&self, p: Point3) -> bool {
        p.x >= self.min.x
            && p.x < self.max.x
            && p.y >= self.min.y
            && p.y < self.max.y
            && p.z >= self.min.z
            && p.z < self.max.z
    }

    /// Returns the squared distance from a point to the bounding box or zero if the point is inside it.
    fn distance_squared(&self, p: Point3) -> f64 {
        let dx = (self.min.x - p.x).max(p.x - self.max.x).max(0.);
        let dy = (self.min.y - p.y).max(p.y - self.max.y).max(0.);
        let dz = (self.min.z - p.z).max(p.z - self.max.z).max(0.);

        dx * dx + dy * dy + dz * dz
    }

    /// Returns the distance from a point to the bounding box or zero if the point is inside it.
    pub fn distance(&self, p: Point3) -> f64 {
        self.distance_squared(p).sqrt()
    }

    /// Expand bounding box by a given amount in all dimensions
    pub fn expand(&mut self, delta: f64) {
        let expansion = Vector3::new(delta, delta, delta);
        self.min -= expansion;
        self.max += expansion;
    }

    /// Give the vector along the box diagonal from the minimum point to the maximum point
    pub fn diagonal(&self) -> Vector3 {
        self.max - self.min
    }

    /// Compute the surface area of the six faces of the bounding box
    pub fn surface_area(&self) -> f64 {
        let diagonal = self.diagonal();
        // each plane xy, xz and yz is present two times on the bounding box
        2. * (diagonal.x * diagonal.y + diagonal.x * diagonal.z + diagonal.y * diagonal.z)
    }

    /// Compute volume of the bounding box
    pub fn volume(&self) -> f64 {
        let diagonal = self.diagonal();
        diagonal.x * diagonal.y * diagonal.z
    }

    /// Returns the index of which of the three axes is longest. This is
    /// usefull, for example, when deciding which axis to subdivide when building some of the ray-intersection
    /// acceleration structures
    pub fn max_dimension(&self) -> Axis {
        let diagonal = self.diagonal();

        if diagonal.x > diagonal.y && diagonal.x > diagonal.z {
            Axis::X
        } else if diagonal.y > diagonal.z {
            Axis::Y
        } else {
            Axis::Z
        }
    }

    /// Linearly interpolates between the corners of the box by given amount in each dimension.
    ///
    /// # Arguments
    /// * `x_amount` - Amount of interpolation desired on x-axis.
    /// * `y_amount` - Amount of interpolation desired on y-axis.
    /// * `z_amount` - Amount of interpolation desired on z-axis.
    ///
    /// # Returns
    /// * A point inside the bounding box
    pub fn lerp(&self, x_amount: f64, y_amount: f64, z_amount: f64) -> Point3 {
        Point3::new(
            lerp(self.min.x, self.max.x, x_amount),
            lerp(self.min.y, self.max.y, y_amount),
            lerp(self.min.z, self.max.z, z_amount),
        )
    }

    /// Converts a point into normalized box coordinates.
    /// It is the inverse of lerp function. In other words :
    /// Offset(min)  -> 0
    /// Offset(max)  -> 1
    /// Offset(center) -> 0.5
    ///
    /// # Examples
    ///
    /// ```
    /// use math::Point3;
    /// use processing::BoundingBox3;
    ///
    /// let min = Point3::new(0., -1., 1.);
    /// let max = Point3::new(4., 5., 6.);
    /// let bbox = BoundingBox3::try_new(min, max).unwrap();
    ///
    /// let min_offset = bbox.offset(min);
    /// assert_eq!(min_offset.x, 0.);
    /// assert_eq!(min_offset.y, 0.);
    /// assert_eq!(min_offset.z, 0.);
    ///
    /// let max_offset = bbox.offset(max);
    /// assert_eq!(max_offset.x, 1.);
    /// assert_eq!(max_offset.y, 1.);
    /// assert_eq!(max_offset.z, 1.);
    ///
    /// let center_offset = bbox.offset(Point3::new(2., 2., 3.5));
    /// assert_eq!(center_offset.x, 0.5);
    /// assert_eq!(center_offset.y, 0.5);
    /// assert_eq!(center_offset.z, 0.5);
    /// ```
    pub fn offset(&self, p: Point3) -> Vector3 {
        let from_min_corner = p - self.min;

        Vector3::new(
            from_min_corner.x / (self.max.x - self.min.x),
            from_min_corner.y / (self.max.y - self.min.y),
            from_min_corner.z / (self.max.z - self.min.z),
        )
    }

    /// Tells if a bounding box is empty
    pub fn is_empty(&self) -> bool {
        self.min.near(self.max)
    }

    /// Returns center and radius of sphere that bounds the bounding box
    pub fn bounding_sphere(&self) -> BoundingSphere3 {
        let center = Point3::new(
            (self.min.x + self.max.x) / 2.,
            (self.min.y + self.max.y) / 2.,
            (self.min.z + self.max.z) / 2.,
        );
        let radius = if self.inside(center) {
            center.distance_to(self.max)
        } else {
            0.
        };
        BoundingSphere3::new(center, radius)
    }
}

impl Index<usize> for BoundingBox3 {
    type Output = Point3;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.min,
            1 => &self.max,
            _ => panic!("BoundingBox3 index must be 0 or 1"),
        }
    }
}

impl Default for BoundingBox3 {
    /// Creates a infinite bounding box
    fn default() -> Self {
        let min_value = f64::MIN;
        let max_value = f64::MAX;

        let min = Point3::new(min_value, min_value, min_value);
        let max = Point3::new(max_value, max_value, max_value);

        Self { min, max }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constructor_bbox3() {
        let bbox = BoundingBox3::try_new(Point3::default(), Point3::new(1., 2., 3.));
        assert!(bbox.is_ok());
    }

    #[test]
    fn test_degenerated_points_constructor_bbox3() {
        let bbox = BoundingBox3::try_new(Point3::default(), Point3::new(-1., 2., 3.));
        assert!(matches!(bbox, Err(Error::DegeneratedBoundaries)));
    }

    #[test]
    fn test_constructor_bbox2() {
        let bbox = BoundingBox2::try_new(Point2::default(), Point2::new(1., 2.));
        assert!(bbox.is_ok());
    }

    #[test]
    fn test_degenerated_points_constructor_bbox2() {
        let bbox = BoundingBox2::try_new(Point2::default(), Point2::new(-1., -2.));
        assert!(matches!(bbox, Err(Error::DegeneratedBoundaries)));
    }

    #[test]
    fn test_bbox3_corner() {
        let bbox = BoundingBox3::try_new(Point3::default(), Point3::new(1., 2., 3.)).unwrap();

        // Expected point must have following coordinates (min.x, max.y, min.z)
        let corner = bbox.corner(2);
        assert_eq!(corner.x, 0.);
        assert_eq!(corner.y, 2.);
        assert_eq!(corner.z, 0.);

        // Expected point must have following coordinates (max.x, min.y, max.z)
        let corner = bbox.corner(5);
        assert_eq!(corner.x, 1.);
        assert_eq!(corner.y, 0.);
        assert_eq!(corner.z, 3.);
    }

    #[test]
    fn test_bbox3_indexing() {
        let bbox = BoundingBox3::try_new(Point3::default(), Point3::new(1., 2., 3.)).unwrap();

        let min = bbox[0];
        assert_eq!(min.x, 0.);
        assert_eq!(min.y, 0.);
        assert_eq!(min.z, 0.);

        let max = bbox[1];
        assert_eq!(max.x, 1.);
        assert_eq!(max.y, 2.);
        assert_eq!(max.z, 3.);
    }

    #[test]
    fn test_bbox2_corner() {
        let bbox = BoundingBox2::try_new(Point2::default(), Point2::new(1., 2.)).unwrap();

        // Expected point must have following coordinates (max.x, min.y)
        let corner = bbox.corner(1);
        assert_eq!(corner.x, 1.);
        assert_eq!(corner.y, 0.);

        // Expected point must have following coordinates (min.x, max.y)
        let corner = bbox.corner(2);
        assert_eq!(corner.x, 0.);
        assert_eq!(corner.y, 2.);
    }

    #[test]
    fn test_bbox2_indexing() {
        let bbox = BoundingBox2::try_new(Point2::default(), Point2::new(1., 2.)).unwrap();

        let min = bbox[0];
        assert_eq!(min.x, 0.);
        assert_eq!(min.y, 0.);

        let max = bbox[1];
        assert_eq!(max.x, 1.);
        assert_eq!(max.y, 2.);
    }

    #[test]
    fn test_bbox3_union_with_point() {
        let bbox = BoundingBox3::try_new(Point3::default(), Point3::new(5., 5., 5.)).unwrap();
        let p = Point3::new(1.0, -2.0, 7.);

        let union = bbox.union_with_point(p);
        assert_eq!(union.min.x, 0.);
        assert_eq!(union.min.y, -2.);
        assert_eq!(union.min.z, 0.);

        assert_eq!(union.max.x, 5.);
        assert_eq!(union.max.y, 5.);
        assert_eq!(union.max.z, 7.);
    }

    #[test]
    fn test_bbox2_union_with_point() {
        let bbox = BoundingBox2::try_new(Point2::default(), Point2::new(5., 5.)).unwrap();
        let p = Point2::new(-1.0, 7.0);

        let union = bbox.union_with_point(p);
        assert_eq!(union.min.x, -1.);
        assert_eq!(union.min.y, 0.);

        assert_eq!(union.max.x, 5.);
        assert_eq!(union.max.y, 7.);
    }

    #[test]
    fn test_bbox3_union() {
        let bbox1 = BoundingBox3::try_new(Point3::default(), Point3::new(5., 5., 5.)).unwrap();
        let bbox2 =
            BoundingBox3::try_new(Point3::new(-1., -0.5, 0.3), Point3::new(5., 6., 4.)).unwrap();

        let union = bbox1.union(bbox2);

        assert_eq!(union.min.x, -1.);
        assert_eq!(union.min.y, -0.5);
        assert_eq!(union.min.z, 0.);

        assert_eq!(union.max.x, 5.);
        assert_eq!(union.max.y, 6.);
        assert_eq!(union.max.z, 5.);
    }

    #[test]
    fn test_bbox3_intersect() {
        let bbox1 = BoundingBox3::try_new(Point3::default(), Point3::new(5., 5., 5.)).unwrap();
        let bbox2 =
            BoundingBox3::try_new(Point3::new(-1., -0.5, 0.3), Point3::new(5., 6., 4.)).unwrap();

        let intersect = bbox1.intersect(bbox2);

        assert_eq!(intersect.min.x, 0.);
        assert_eq!(intersect.min.y, 0.);
        assert_eq!(intersect.min.z, 0.3);

        assert_eq!(intersect.max.x, 5.);
        assert_eq!(intersect.max.y, 5.);
        assert_eq!(intersect.max.z, 4.);
    }

    #[test]
    fn test_bbox2_union() {
        let bbox1 = BoundingBox2::try_new(Point2::default(), Point2::new(5., 5.)).unwrap();
        let bbox2 = BoundingBox2::try_new(Point2::new(-1., 0.3), Point2::new(4., 6.)).unwrap();

        let union = bbox1.union(bbox2);

        assert_eq!(union.min.x, -1.);
        assert_eq!(union.min.y, 0.);

        assert_eq!(union.max.x, 5.);
        assert_eq!(union.max.y, 6.);
    }

    #[test]
    fn test_bbox2_intersect() {
        let bbox1 = BoundingBox2::try_new(Point2::default(), Point2::new(5., 5.)).unwrap();
        let bbox2 = BoundingBox2::try_new(Point2::new(-1., 0.3), Point2::new(4., 6.)).unwrap();

        let intersect = bbox1.intersect(bbox2);

        assert_eq!(intersect.min.x, 0.);
        assert_eq!(intersect.min.y, 0.3);

        assert_eq!(intersect.max.x, 4.);
        assert_eq!(intersect.max.y, 5.);
    }

    #[test]
    fn test_bbox2_overlap() {
        let bbox1 = BoundingBox2::try_new(Point2::default(), Point2::new(5., 5.)).unwrap();
        let bbox2 = BoundingBox2::try_new(Point2::new(-1., 0.3), Point2::new(4., 6.)).unwrap();

        assert!(bbox1.overlaps(bbox2));
    }

    #[test]
    fn test_bbox3_overlap() {
        let bbox1 = BoundingBox3::try_new(Point3::default(), Point3::new(5., 5., 3.)).unwrap();
        let bbox2 =
            BoundingBox3::try_new(Point3::new(-1., 0.3, -0.5), Point3::new(4., 6., 7.)).unwrap();

        assert!(bbox1.overlaps(bbox2));
    }

    #[test]
    fn test_bbox3_inside() {
        let bbox = BoundingBox3::try_new(Point3::default(), Point3::new(5., 5., 5.)).unwrap();
        assert!(bbox.inside(Point3::new(1., 2., 3.)));
        assert!(!bbox.inside(Point3::new(-1., 2., 3.)));
        assert!(bbox.inside(Point3::new(5., 5., 5.)));
    }

    #[test]
    fn test_bbox3_inside_exclusive() {
        let bbox = BoundingBox3::try_new(Point3::default(), Point3::new(5., 5., 5.)).unwrap();
        assert!(bbox.inside_exclusive(Point3::new(1., 2., 3.)));
        assert!(!bbox.inside_exclusive(Point3::new(-1., 2., 3.)));
        assert!(!bbox.inside_exclusive(Point3::new(5., 5., 5.)));
    }

    #[test]
    fn test_bbox2_inside() {
        let bbox = BoundingBox2::try_new(Point2::default(), Point2::new(5., 5.)).unwrap();
        assert!(bbox.inside(Point2::new(1., 2.)));
        assert!(!bbox.inside(Point2::new(-1., 2.)));
        assert!(bbox.inside(Point2::new(5., 5.)));
    }

    #[test]
    fn test_bbox2_inside_exclusive() {
        let bbox = BoundingBox2::try_new(Point2::default(), Point2::new(5., 5.)).unwrap();
        assert!(bbox.inside_exclusive(Point2::new(1., 2.)));
        assert!(!bbox.inside_exclusive(Point2::new(-1., 2.)));
        assert!(!bbox.inside_exclusive(Point2::new(5., 5.)));
    }

    #[test]
    fn test_distance_from_bbox2() {
        let bbox = BoundingBox2::try_new(Point2::new(1., 0.), Point2::new(5., 5.)).unwrap();

        let expected_squared_distance: f64 = 8.;
        assert_eq!(
            bbox.distance(Point2::new(-1., -2.)),
            expected_squared_distance.sqrt()
        );

        assert_eq!(
            bbox.distance(Point2::new(7., 7.)),
            expected_squared_distance.sqrt()
        );

        assert_eq!(bbox.distance(Point2::new(1., 2.)), 0.);
    }

    #[test]
    fn test_distance_from_bbox3() {
        let bbox = BoundingBox3::try_new(Point3::new(1., 0., 0.), Point3::new(5., 5., 6.)).unwrap();

        let expected_squared_distance: f64 = 12.;
        assert_eq!(
            bbox.distance(Point3::new(-1., -2., -2.)),
            expected_squared_distance.sqrt()
        );

        assert_eq!(
            bbox.distance(Point3::new(7., 7., 8.)),
            expected_squared_distance.sqrt()
        );

        assert_eq!(bbox.distance(Point3::new(1., 2., 3.)), 0.);
    }

    #[test]
    fn test_bbox2_expand() {
        let mut bbox = BoundingBox2::try_new(Point2::default(), Point2::new(4., 5.)).unwrap();
        bbox.expand(2.5);

        assert!(bbox.min.near(Point2::new(-2.5, -2.5)));
        assert!(bbox.max.near(Point2::new(6.5, 7.5)));
    }

    #[test]
    fn test_bbox3_expand() {
        let mut bbox = BoundingBox3::try_new(Point3::default(), Point3::new(4., 5., 7.)).unwrap();
        bbox.expand(2.5);

        assert!(bbox.min.near(Point3::new(-2.5, -2.5, -2.5)));
        assert!(bbox.max.near(Point3::new(6.5, 7.5, 9.5)));
    }

    #[test]
    fn test_bbox3_diagonal() {
        let bbox =
            BoundingBox3::try_new(Point3::new(0., 1., -1.), Point3::new(4., 5., 7.)).unwrap();
        let diagonal = bbox.diagonal();

        assert_eq!(diagonal.x, 4.);
        assert_eq!(diagonal.y, 4.);
        assert_eq!(diagonal.z, 8.);
    }

    #[test]
    fn test_bbox2_diagonal() {
        let bbox = BoundingBox2::try_new(Point2::new(0., -1.), Point2::new(4., 5.)).unwrap();
        let diagonal = bbox.diagonal();

        assert_eq!(diagonal.x, 4.);
        assert_eq!(diagonal.y, 6.);
    }

    #[test]
    fn test_bbox2_area() {
        let bbox = BoundingBox2::try_new(Point2::new(0., -1.), Point2::new(4., 5.)).unwrap();
        assert_eq!(bbox.area(), 24.);
    }

    #[test]
    fn test_bbox3_volume() {
        let bbox =
            BoundingBox3::try_new(Point3::new(0., 1., -1.), Point3::new(4., 5., 7.)).unwrap();
        assert_eq!(bbox.volume(), 128.);
    }

    #[test]
    fn test_bbox3_surface_area() {
        let bbox =
            BoundingBox3::try_new(Point3::new(0., 1., -1.), Point3::new(6., 5., 2.)).unwrap();
        assert_eq!(bbox.surface_area(), 108.);
    }

    #[test]
    fn test_bbox2_max_dimension() {
        let bbox = BoundingBox2::try_new(Point2::new(0., -1.), Point2::new(4., 5.)).unwrap();
        assert_eq!(bbox.max_dimension(), Axis::Y);

        let bbox2 = BoundingBox2::try_new(Point2::new(-1., 1.), Point2::new(4., 5.)).unwrap();
        assert_eq!(bbox2.max_dimension(), Axis::X);

        let bbox3 = BoundingBox2::try_new(Point2::new(-1., 1.), Point2::new(4., 6.)).unwrap();
        assert_eq!(bbox3.max_dimension(), Axis::Y);
    }

    #[test]
    fn test_bbox3_max_dimension() {
        let bbox =
            BoundingBox3::try_new(Point3::new(0., 1., -1.), Point3::new(6., 6., 2.)).unwrap();
        assert_eq!(bbox.max_dimension(), Axis::X);

        let bbox2 =
            BoundingBox3::try_new(Point3::new(0., -1., -1.), Point3::new(6., 6., 2.)).unwrap();
        assert_eq!(bbox2.max_dimension(), Axis::Y);

        let bbox3 =
            BoundingBox3::try_new(Point3::new(0., 1., -1.), Point3::new(6., 6., 8.)).unwrap();
        assert_eq!(bbox3.max_dimension(), Axis::Z);

        let bbox4 = BoundingBox3::try_new(Point3::default(), Point3::new(6., 6., 6.)).unwrap();
        assert_eq!(bbox4.max_dimension(), Axis::Z);
    }

    #[test]
    fn test_bbox3_lerp() {
        let min = Point3::new(0., 1., -1.);
        let max = Point3::new(6., 6., 2.);
        let bbox = BoundingBox3::try_new(min, max).unwrap();

        let lerp_0 = bbox.lerp(0., 0., 0.);
        assert!(lerp_0.near(min));

        let lerp_1 = bbox.lerp(1., 1., 1.);
        assert!(lerp_1.near(max));

        let lerp = bbox.lerp(0.5, 0.1, 0.3);
        assert!(lerp.near(Point3::new(3., 1.5, -0.1)));
    }

    #[test]
    fn test_bbox2_lerp() {
        let min = Point2::new(0., -1.);
        let max = Point2::new(4., 5.);
        let bbox = BoundingBox2::try_new(min, max).unwrap();

        let lerp_0 = bbox.lerp(0., 0.);
        assert!(lerp_0.near(min));

        let lerp_1 = bbox.lerp(1., 1.);
        assert!(lerp_1.near(max));

        let lerp = bbox.lerp(0.5, 0.1);
        assert!(lerp.near(Point2::new(2., -0.4)));
    }

    #[test]
    fn test_bbox3_bounding_sphere_computation() {
        let min = Point3::new(0., 1., -1.);
        let max = Point3::new(6., 6., 2.);
        let bbox = BoundingBox3::try_new(min, max).unwrap();

        let bsphere = bbox.bounding_sphere();
        assert!(bsphere.center.near(Point3::new(3., 3.5, 0.5)));
        assert_eq!(bsphere.radius, 17.5_f64.sqrt());
    }
}
