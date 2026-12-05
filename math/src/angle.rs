use std::f64::consts::PI;

pub enum Angle {
    Degree(f64),
    Radian(f64),
}

impl Angle {
    pub fn degree(&self) -> f64 {
        match self {
            Angle::Degree(angle) => *angle,
            Angle::Radian(angle) => angle * 180.0 / PI,
        }
    }

    pub fn radian(&self) -> f64 {
        match self {
            Angle::Degree(angle) =>  angle * PI / 180.0,
            Angle::Radian(angle) => *angle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_degree_to_rad() {
        let angle = Angle::Degree(90.0);
        assert_eq!(angle.radian(), PI / 2.0);
    }

    #[test]
    fn test_rad_to_degree() {
        let angle = Angle::Radian(PI / 2.0);
        assert_eq!(angle.degree(), 90.0);
    }
}