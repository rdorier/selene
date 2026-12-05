/// Evaluates a provided polynomial using Horner's method,
/// which is based on the equivalence : c0 + c1x + c2x² + ... = c0 + x(c1 + x(c2+...))
#[macro_export]
macro_rules! evaluate_polynomial {
    // trivial case whith only last coefficient c0 (with no x term) => c0 is the result
    ($x:expr, $c0:expr) => { $c0 as f64 };
    ( $x:expr, $c0:expr, $( $rest:expr ),+ ) => {
        {
            let __x: f64 = $x.into();
            <f64 as $crate::algebra::fused_multiply_add::Fma>::fma(__x, evaluate_polynomial!(__x, $($rest),+), $c0 as f64)
        }
    };
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_polynomial_evaluation_trivial_case() {
        // should return c0 value
        assert_eq!(evaluate_polynomial!(214., 6.), 6.);
    }

    #[test]
    fn test_polynomial_evaluation() {
        // p(t) = 1 + 2t + 3t² at t = 2, should give a result of 17
        assert_eq!(evaluate_polynomial!(2., 1., 2., 3.), 17.);
    }
}
