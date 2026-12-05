// Compute the Fused multiply add operation giving a * b + c
pub trait Fma {
    type Output;
    fn fma(a: Self::Output, b: Self::Output, c: Self::Output) -> Self::Output;
}

impl Fma for f64 {
    type Output = f64;
    fn fma(a: Self::Output, b: Self::Output, c: Self::Output) -> Self::Output {
        b.mul_add(a, c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fma() {
        assert_eq!(f64::fma(1., 2., 3.), 5.);

        let m = 10.0_f64;
        let x = 4.0_f64;
        let b = 60.0_f64;
        assert_eq!(f64::fma(m, x, b), 100.0);
    }
}
