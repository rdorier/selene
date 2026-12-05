#[derive(Debug)]
pub enum Error {
    DegeneratedBoundaries,
    NormsEqualsZero,
    Internal(math::Error),
}

impl From<math::Error> for Error {
    fn from(error: math::Error) -> Self {
        match error {
            math::Error::NormsEqualsZero => Error::NormsEqualsZero,
            _ => Error::Internal(error),
        }
    }
}
