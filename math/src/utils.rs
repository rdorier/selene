use crate::Error;

/// Safe version of inverse sinus function so that if provided value is slightly outside of the legal range [-1, 1],
/// a reasonnable result is returned rather than NaN.
/// If the given value is way to away from range, it will returns None.
#[inline]
pub fn safe_asin(x: f64) -> Result<f64, Error> {
    if (x.abs() - 1.) >= f64::EPSILON {
        return Err(Error::OverlyOutOfRange);
    }
    Ok(x.clamp(-1., 1.).asin())
}

/// Safe version of inverse cosinus function so that if provided value is slightly outside of the legal range [-1, 1],
/// a reasonnable result is returned rather than NaN.
/// If the given value is way to away from range, it will returns None.
#[inline]
pub fn safe_acos(x: f64) -> Result<f64, Error> {
    if (x.abs() - 1.) >= f64::EPSILON {
        return Err(Error::OverlyOutOfRange);
    }
    Ok(x.clamp(-1., 1.).acos())
}

/// Safe version of square root function.
#[inline]
pub fn safe_sqrt(x: f64) -> Result<f64, Error> {
    // not too negative
    if x < -1e-3 {
        return Err(Error::OverlyNegativeValue);
    }

    Ok(x.max(0.).sqrt())
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, PI};

    use super::*;

    #[test]
    fn test_safe_asin() {
        let value = FRAC_PI_2;
        assert_eq!(safe_asin(value.sin()).unwrap(), value);
    }

    #[test]
    fn test_safe_asin_unsafe_value() {
        let value = 1. + 1.22e-17;
        assert_eq!(safe_asin(value).unwrap(), FRAC_PI_2);

        let neg_value = -1. + -1.22e-17;
        assert_eq!(safe_asin(neg_value).unwrap(), -FRAC_PI_2);
    }

    #[test]
    fn test_safe_asin_broad_unsafe_value() {
        let value = 1.1;
        assert!(matches!(safe_asin(value), Err(Error::OverlyOutOfRange)));

        let neg_value = -1.1;
        assert!(matches!(safe_asin(neg_value), Err(Error::OverlyOutOfRange)));
    }

    #[test]
    fn test_safe_acos() {
        let value = FRAC_PI_2;
        assert_eq!(safe_acos(value.cos()).unwrap(), value);
    }

    #[test]
    fn test_safe_acos_unsafe_value() {
        let value = 1. + 1.22e-17;
        assert_eq!(safe_acos(value).unwrap(), 0.);

        let neg_value = -1. + -1.22e-17;
        assert_eq!(safe_acos(neg_value).unwrap(), PI);
    }

    #[test]
    fn test_safe_acos_broad_unsafe_value() {
        let value = 1.1;
        assert!(matches!(safe_acos(value), Err(Error::OverlyOutOfRange)));

        let neg_value = -1.1;
        assert!(matches!(safe_acos(neg_value), Err(Error::OverlyOutOfRange)));
    }

    #[test]
    fn test_safe_sqrt() {
        assert_eq!(safe_sqrt(25.).unwrap(), 5.);
    }

    #[test]
    fn test_safe_sqrt_unsafe_values() {
        assert_eq!(safe_sqrt(-1e-4).unwrap(), 0.);

        assert!(matches!(safe_sqrt(-1.), Err(Error::OverlyNegativeValue)));
    }
}
