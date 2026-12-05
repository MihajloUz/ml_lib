use crate::errors::MatrixError;

#[derive(Debug)]
pub struct Matrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>
}

impl<T> Matrix<T> {
    pub fn new(rows: usize, cols: usize, data: Vec<T>) -> Result<Self, MatrixError> {
        if data.len() != rows * cols {
            return Err(MatrixError::RowsColumnDataMismatch {expected: rows * cols, got: data.len() } );
        }
        Ok(Self{
            rows,
            cols,
            data
        })
    }
}
