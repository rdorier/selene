pub trait Norm {
    fn length(&self) -> f64;
    fn length_squared(&self) -> f64;
    /// L1 norm is a way to measure the "length" or "magnitude" of a vector by summing the absolute values of its components.
    /// Also known as Manhattan norm.
    fn l1_norm(&self) -> f64;
}
