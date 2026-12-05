use math::{Norm, Normalizable, Unit, Vector3};

/// Compact representation for unit vectors.
/// It projects a vector on an octohedron inscribed in the unit sphere.
/// See [PBR Book article](https://www.pbr-book.org/4ed/Geometry_and_Transformations/Spherical_Geometry#fig:octahedral-vec-parameterization) for more details
pub struct OctohedralVector {
    pub x: u16,
    pub y: u16,
}

impl OctohedralVector {
    /// Encode a given vector component into an integer representation for OctohedralVector.
    /// Representation is bounded into [-1; 1] integer, where :
    /// - 1 is encoded as MAX value of u16
    /// - 0 as 32767 (half MAX value)
    /// - -1 as MIN value of u16
    fn encode(component: f64) -> u16 {
        // TODO : try simplification ?
        (((component + 1.) / 2.).clamp(0., 1.) * u16::MAX as f64) as u16
    }
}

impl From<Unit<Vector3>> for OctohedralVector {
    fn from(v: Unit<Vector3>) -> Self {
        let divided_v = *v / v.l1_norm();

        if divided_v.z >= 0. {
            Self {
                x: OctohedralVector::encode(v.x),
                y: OctohedralVector::encode(v.y),
            }
        } else {
            Self {
                x: OctohedralVector::encode((1. - divided_v.y.abs()).copysign(v.x)),
                y: OctohedralVector::encode((1. - divided_v.x.abs()).copysign(v.y)),
            }
        }
    }
}

impl From<OctohedralVector> for Unit<Vector3> {
    fn from(v: OctohedralVector) -> Self {
        let mut unit_vector_x = -1. + (2. * (v.x as f64 / u16::MAX as f64));
        let mut unit_vector_y = -1. + (2. * (v.y as f64 / u16::MAX as f64));

        // clamp value to stay in integer range [-1, 1] : 0 corresponding to MAX / 2, we may have rounding error giving near 0 values
        if (-1e-4..0.).contains(&unit_vector_x) {
            unit_vector_x = 0.;
        }
        if (-1e-4..0.).contains(&unit_vector_y) {
            unit_vector_y = 0.;
        }

        let mut unit_vector_z = 1. - (unit_vector_x.abs() + unit_vector_y.abs());
        if (-1e-4..0.).contains(&unit_vector_z) {
            unit_vector_z = 0.;
        }

        let new_vector = if unit_vector_z < 0. {
            let x_o = unit_vector_z;
            Vector3::new(
                (1. - unit_vector_y.abs()).copysign(x_o),
                (1. - x_o.abs()).copysign(unit_vector_y),
                unit_vector_z,
            )
        } else {
            Vector3::new(unit_vector_x, unit_vector_y, unit_vector_z)
        };
        new_vector.normalize().unwrap() // SAFETY due to dependent construction of coordinates
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_octohedral_representation_conversion() {
        let unit_x = Vector3::unit_x();
        let octo_unit_x = OctohedralVector::from(unit_x);
        assert_eq!(octo_unit_x.x, u16::MAX);
        assert_eq!(octo_unit_x.y, u16::MAX / 2);

        let unit_y = Vector3::unit_y();
        let octo_unit_y = OctohedralVector::from(unit_y);
        assert_eq!(octo_unit_y.x, u16::MAX / 2);
        assert_eq!(octo_unit_y.y, u16::MAX);

        let unit_z = Vector3::unit_z();
        let octo_unit_z = OctohedralVector::from(unit_z);
        assert_eq!(octo_unit_z.x, u16::MAX / 2);
        assert_eq!(octo_unit_z.y, u16::MAX / 2);

        let neg_unit_x = Unit::try_new(Vector3::new(-1., 0., 0.)).unwrap();
        let octo_neg_unit_x = OctohedralVector::from(neg_unit_x);
        assert_eq!(octo_neg_unit_x.x, u16::MIN);
        assert_eq!(octo_neg_unit_x.y, u16::MAX / 2);

        let neg_unit_y = Unit::try_new(Vector3::new(0., -1., 0.)).unwrap();
        let octo_neg_unit_y = OctohedralVector::from(neg_unit_y);
        assert_eq!(octo_neg_unit_y.x, u16::MAX / 2);
        assert_eq!(octo_neg_unit_y.y, u16::MIN);

        let neg_unit_z = Unit::try_new(Vector3::new(0., 0., -1.)).unwrap();
        let octo_neg_unit_z = OctohedralVector::from(neg_unit_z);
        assert_eq!(octo_neg_unit_z.x, u16::MAX);
        assert_eq!(octo_neg_unit_z.y, u16::MAX);
    }

    #[test]
    fn test_convert_back_octo_repr_to_vector() {
        let octo_unit_x = OctohedralVector {
            x: u16::MAX,
            y: u16::MAX / 2,
        };
        let unit_x = Unit::from(octo_unit_x);
        assert_eq!(unit_x.x, 1.);
        assert_eq!(unit_x.y, 0.);
        assert_eq!(unit_x.z, 0.);

        let octo_unit_y = OctohedralVector {
            x: u16::MAX / 2,
            y: u16::MAX,
        };
        let unit_y = Unit::from(octo_unit_y);
        assert_eq!(unit_y.x, 0.);
        assert_eq!(unit_y.y, 1.);
        assert_eq!(unit_y.z, 0.);

        let octo_unit_z = OctohedralVector {
            x: u16::MAX / 2,
            y: u16::MAX / 2,
        };
        let unit_z = Unit::from(octo_unit_z);
        assert_eq!(unit_z.x, 0.);
        assert_eq!(unit_z.y, 0.);
        assert_eq!(unit_z.z, 1.);
    }
}
