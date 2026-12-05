#[derive(Debug)]
pub enum Error {
    NormsEqualsZero,
    NormsNotEqualsOne,
    OverlyOutOfRange,
    OverlyNegativeValue,
}
