use std::fmt;

#[derive(Debug, PartialEq)]
pub enum MatrixError {
    RowsColumnDataMismatch {expected: usize, got: usize },
}

impl std::error::Error for MatrixError {}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MatrixError::RowsColumnDataMismatch {expected, got} => {
                write!(f, "Expected: {}, got: {}", expected, got)
            }
        }
    }
}
