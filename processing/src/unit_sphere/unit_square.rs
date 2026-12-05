use std::{f64::consts::PI, mem};

use math::{Normalizable, Point2, Unit, Vector3, evaluate_polynomial, safe_sqrt};

use crate::Error;

/// Spherical parameterization using Square-sphere mapping.
/// This parametrization is designed to preserve area : any area on the surface of the sphere maps to a proportional area in
/// the parametric domain. It is continuous and has reasonably low distortion. On the other hand this mapping is designed to preserve area,
/// not to be injective (one-to-one) everywhere
/// Here is an explanation of the parametrization system using unit square :
// 1. The mapping splits the square into 4 sectors (like cutting a pizza into 4 slices)
/// 2. Each sector maps to a hemisphere on the sphere
/// 3. All four corners of the square are at the "seams" where these sectors meet
/// 4. At these seams, all 4 corners converge to the south pole (0, 0, -1), while center (0.5, 0.5) maps to the North Pole (0, 0, 1)
pub struct UnitSquare {}

impl UnitSquare {
    /// Compute vector from square-sphere parametrization. This parametrization is designed to preserve areas.
    pub fn equal_area_square_to_sphere(p: Point2) -> Result<Unit<Vector3>, Error> {
        // transform p to [-1, 1]² and compute absolute values
        let u = 2. * p.x - 1.;
        let v = 2. * p.y - 1.;
        let up = u.abs();
        let vp = v.abs();

        // compute radius r as signed distance from diagonal
        let signed_distance = 1. - (up + vp);
        let d = signed_distance.abs();
        let radius = 1. - d;

        // compute phi angle for square to sphere mapping
        let phi = if radius == 0. {
            PI / 4. // accounts for the 45° rotation with an added PI / 4 term
        } else {
            ((vp - up) / radius + 1.) * PI / 4. // accounts for the 45° rotation with an added PI / 4 term
        };

        // The sign of the signed distance computed earlier indicates whether the  point is in the lower hemisphere
        let z = (1. - radius * radius).copysign(signed_distance);

        // compute cos phi and sin phi in positive quadrant, and copy original sign of u and v to remap those values to the correcto one
        let cos_phi = phi.cos().copysign(u);
        let sin_phi = phi.sin().copysign(v);

        Vector3::new(
            cos_phi * radius * safe_sqrt(2. - radius * radius).unwrap(), // SAFETY radius e [0, 1]
            sin_phi * radius * safe_sqrt(2. - radius * radius).unwrap(), // SAFETY radius e [0, 1]
            z,
        )
        .normalize()
        .map_err(|_| Error::NormsEqualsZero)
    }

    /// Compute parameter on square from a vector. This parametrization is designed to preserve areas
    pub fn equal_area_sphere_to_square(vec: Unit<Vector3>) -> Point2 {
        let x = vec.x.abs();
        let y = vec.y.abs();
        let z = vec.z.abs();

        // compute radius of the sphere
        let radius = safe_sqrt(1. - z).unwrap(); // SAFETY z e [0, 1]

        // compute the argument to atan (detect a = 0 to avoid div-by-zero)
        let a = x.max(y);
        let b = if a == 0. { 0. } else { x.min(y) / a };

        // polynomial approximation of atan(x)*2/pi, x=b
        // Coefficients for 6th degree minimax approximation of atan(x)*2/pi,
        // x=[0,1].
        let c0 = 0.406758566246788489601959989e-5;
        let c1 = 0.636226545274016134946890922156;
        let c2 = 0.61572017898280213493197203466e-2;
        let c3 = -0.247333733281268944196501420480;
        let c4 = 0.881770664775316294736387951347e-1;
        let c5 = 0.419038818029165735901852432784e-1;
        let c6 = -0.251390972343483509333252996350e-1;
        let mut phi = evaluate_polynomial!(b, c0, c1, c2, c3, c4, c5, c6);

        // Extend phi if the input is in the range 45-90 degrees (u<v)
        if x < y {
            phi = 1. - phi;
        }

        // Find (u,v) based on (r,phi)
        let mut v = phi * radius;
        let mut u = radius - v;

        if vec.z < 0. {
            // mirror u,v for southern hemisphere
            mem::swap(&mut u, &mut v);
            u = 1. - u;
            v = 1. - v;
        }

        // Move (u,v) to the correct quadrant based on the signs of (x,y)
        u = u.copysign(vec.x);
        v = v.copysign(vec.y);

        // Transform (u,v) from [-1,1] to [0,1]
        Point2::new(0.5 * (u + 1.), 0.5 * (v + 1.))
    }

    /// Handles the boundary cases of parameter p that are just outside of [0, 1]² and wraps them around to the appropriate valid
    /// coordinates that can be passed to equal_area_square_to_sphere
    pub fn wrap_equal_area_square(p: Point2) -> Point2 {
        let mut fixed_param = p;

        if fixed_param.x < 0. {
            fixed_param.x = -fixed_param.x;
            fixed_param.y = 1. - fixed_param.y;
        } else if fixed_param.x > 1. {
            fixed_param.x = 2. - fixed_param.x;
            fixed_param.y = 1. - fixed_param.y;
        }

        if fixed_param.y < 0. {
            fixed_param.x = 1. - fixed_param.x;
            fixed_param.y = -fixed_param.y;
        } else if fixed_param.y > 1. {
            fixed_param.x = 1. - fixed_param.x;
            fixed_param.y = 2. - fixed_param.y;
        }

        fixed_param
    }
}

#[cfg(test)]
mod tests {
    use math::Norm;

    use super::*;

    #[test]
    fn test_landmarks() {
        // 1. The mapping splits the square into 4 sectors (like cutting a pizza into 4 slices)
        // 2. Each sector maps to a hemisphere on the sphere
        // 3. All four corners of the square are at the "seams" where these sectors meet
        // 4. At these seams, all 4 corners converge to the south pole (0, 0, -1)
        // So :
        // - The center (0.5, 0.5) maps to the North Pole (0, 0, 1)
        // - The four corners (0,0), (1,0), (0,1), (1,1) all map to the South Pole (0, 0, -1)
        // - The edges map to great circles radiating from the poles
        // - The interior points fill the sphere uniformly
        let tests = vec![
            // (u, v) -> (x, y, z)
            (0.0, 0.0, 0.0, 0.0, -1.0),
            (1.0, 0.0, 0.0, 0.0, -1.0),
            (0.0, 1.0, 0.0, 0.0, -1.0),
            (1.0, 1.0, 0.0, 0.0, -1.0),
            (0.5, 0.5, 0.0, 0.0, 1.0),
            (0.0, 0.5, -1.0, 0.0, 0.0),
            (0.5, 0.0, 0.0, -1.0, 0.0),
            (
                0.25,
                0.25,
                -std::f64::consts::FRAC_1_SQRT_2,
                -std::f64::consts::FRAC_1_SQRT_2,
                0.0,
            ),
            (
                0.75,
                0.25,
                std::f64::consts::FRAC_1_SQRT_2,
                -std::f64::consts::FRAC_1_SQRT_2,
                0.0,
            ),
        ];

        for (u, v, exp_x, exp_y, exp_z) in tests {
            let result = UnitSquare::equal_area_square_to_sphere(Point2::new(u, v)).unwrap();
            assert!(
                (result.x - exp_x).abs() < 1e-10,
                "landmark ({},{}) failed: expected ({},{},{}), got ({},{},{})",
                u,
                v,
                exp_x,
                exp_y,
                exp_z,
                result.x,
                result.y,
                result.z
            );
        }
    }

    /// A tiny square of area dA_square = dx * dy in the 2D parameter space mapped to sphere as a tiny curved
    /// patch of area dA_sphere. For an equal area-mapping, the ratio dA_sphere / dA_square must be constant
    /// everywhere on the sphere. Since the total area of the unit sphere is 4 PI and the total area of the unit
    /// square is 1, that constant must be 4 PI.
    #[test]
    fn test_jacobian_area() {
        const EPSILON: f64 = 1e-5;
        const TARGET_AREA: f64 = 4.0 * PI;

        // Sample interior points, avoiding the diagonals and seams
        const SAMPLE_NUMBERS: usize = 40;
        const X_NOISE_OFFSET: f64 = 0.013;
        const Y_NOISE_OFFSET: f64 = 0.027;
        for i in 1..SAMPLE_NUMBERS {
            for j in 1..SAMPLE_NUMBERS {
                let x = (i as f64) / (SAMPLE_NUMBERS as f64) + X_NOISE_OFFSET;
                let y = (j as f64) / (SAMPLE_NUMBERS as f64) + Y_NOISE_OFFSET;

                // Skip points near the r==0 diagonal (phi kink)
                let u = 2.0 * x - 1.0;
                let v = 2.0 * y - 1.0;
                let up = u.abs();
                let vp = v.abs();
                let dist_to_diag = (up + vp - 1.0).abs();
                if dist_to_diag < 0.08 {
                    continue;
                }

                // Compute Jacobian area element via finite differences
                let p = UnitSquare::equal_area_square_to_sphere(Point2::new(x, y)).unwrap();
                let px =
                    UnitSquare::equal_area_square_to_sphere(Point2::new(x + EPSILON, y)).unwrap(); // move a bit on x
                let py =
                    UnitSquare::equal_area_square_to_sphere(Point2::new(x, y + EPSILON)).unwrap(); // move a bit on y

                // Form two tangent vectors
                let a = px - p;
                let b = py - p;

                // Cross product of both tangent vectors gives a vector with its magnitude = area of parallelogram
                let cross = a.cross(&b);
                let area = cross.length() / (EPSILON * EPSILON); // divide by epsilon² to get area per unit square area

                let deviation = (area - TARGET_AREA).abs() / TARGET_AREA;

                assert!(deviation < 1e-3);
            }
        }
    }

    /// Vector computed from parameter on sphere, must give same parameter when mapped tounit square
    #[test]
    fn test_inverse_mapping() {
        const TOLERANCE: f64 = 1e-5;
        const SAMPLE_NUMBERS: usize = 200;

        for i in 0..SAMPLE_NUMBERS {
            for j in 0..SAMPLE_NUMBERS {
                let x = (i as f64) / SAMPLE_NUMBERS as f64;
                let y = (j as f64) / SAMPLE_NUMBERS as f64;

                // compute vector from param
                let v = UnitSquare::equal_area_square_to_sphere(Point2::new(x, y)).unwrap();
                // compute back param from vector
                let point = UnitSquare::equal_area_sphere_to_square(v);

                // verify error on both axis
                let x_error = (x - point.x).abs();
                assert!(x_error < TOLERANCE);
                let y_error = (y - point.y).abs();
                assert!(y_error < TOLERANCE);
            }
        }
    }
}
