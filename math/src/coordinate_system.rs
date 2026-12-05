use crate::Vector3;

#[derive(Debug, PartialEq)]
pub enum Axis {
    X,
    Y,
    Z,
}

pub struct CoordinateSystem {
    pub x_axis: Vector3,
    pub y_axis: Vector3,
    pub z_axis: Vector3,
}

impl CoordinateSystem {
    pub fn new(v1: Vector3, v2: Vector3, v3: Vector3) -> Self {
        // TODO : check that system is orthogonal and right-handed ? I guess no because PBR is left handed in its implementation
        Self {
            x_axis: v1,
            y_axis: v2,
            z_axis: v3,
        }
    }

    /// Construct a local coordinate system from a single given vector
    /// Implementation from PBR book : https://pbr-book.org/4ed/Geometry_and_Transformations/Vectors#CoordinateSystemfromaVector
    pub fn from_vector(v: Vector3) -> Self {
        let sign = 1.0_f64.copysign(v.z);
        let a = -1. / (sign + v.z);
        let b = v.x * v.y * a;

        let y_axis = Vector3::new(1. + sign * (v.x * v.x) * a, sign * b, -sign * v.x);
        let z_axis = Vector3::new(b, sign + (v.y * v.y) * a, -v.y);

        Self {
            x_axis: v,
            y_axis,
            z_axis,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coordinates_system_from_vector() {
        let new_coords_sys = CoordinateSystem::from_vector(*Vector3::unit_x());
        // WARNING : its a left-handed coordinates system
        assert!(new_coords_sys.y_axis.colinear_to(&Vector3::unit_z()));
        assert!(new_coords_sys.z_axis.colinear_to(&Vector3::unit_y()));
    }
}
