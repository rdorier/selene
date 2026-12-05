use std::ops::Deref;

use crate::{Error, Norm};

/// Structure offering a convenient way to ensure a vector has been normalized
#[derive(Copy, Clone, Debug, Default)]
pub struct Unit<T>(T);

impl<T: Norm> Unit<T> {
    pub fn try_new(value: T) -> Result<Self, Error> {
        if (value.length() - 1.0).abs() <= f64::EPSILON {
            Ok(Self(value))
        } else {
            Err(Error::NormsNotEqualsOne)
        }
    }

    pub fn length(&self) -> f64 {
        1.0
    }
}

impl<T: Norm> Deref for Unit<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub trait Normalizable {
    type Output;
    fn normalize(&self) -> Result<Unit<Self::Output>, Error>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vector3;

    #[test]
    fn test_create_unit() {
        let v = Vector3::new(1., 0., 0.);
        let unit = Unit::try_new(v);

        assert!(unit.is_ok());
    }

    #[test]
    fn test_create_unit_with_non_normalized_vector() {
        let v = Vector3::new(1., 1., 0.);
        let unit = Unit::try_new(v);

        assert!(unit.is_err());
    }
}
