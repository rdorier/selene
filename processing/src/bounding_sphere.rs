use math::{Point2, Point3};

use crate::{BoundingBox2, BoundingBox3};

pub struct BoundingSphere2 {
    pub center: Point2,
    pub radius: f64,
}

impl BoundingSphere2 {
    pub fn new(center: Point2, radius: f64) -> Self {
        Self { center, radius }
    }
}

impl From<BoundingBox2> for BoundingSphere2 {
    fn from(bbox: BoundingBox2) -> Self {
        let center = Point2::new(
            (bbox.min.x + bbox.max.x) / 2.,
            (bbox.min.y + bbox.max.y) / 2.,
        );
        let radius = center.distance_to(bbox.max);

        Self { center, radius }
    }
}

pub struct BoundingSphere3 {
    pub center: Point3,
    pub radius: f64,
}

impl BoundingSphere3 {
    pub fn new(center: Point3, radius: f64) -> Self {
        Self { center, radius }
    }
}

impl From<BoundingBox3> for BoundingSphere3 {
    fn from(bbox: BoundingBox3) -> Self {
        let center = Point3::new(
            (bbox.min.x + bbox.max.x) / 2.,
            (bbox.min.y + bbox.max.y) / 2.,
            (bbox.min.z + bbox.max.z) / 2.,
        );
        let radius = center.distance_to(bbox.max);

        Self { center, radius }
    }
}
