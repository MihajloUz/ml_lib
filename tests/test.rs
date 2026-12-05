use test_case::test_case;

use ml_lib::matrix::Matrix;

#[test_case(2, 3, vec![1, 1, 1, 1, 1, 1] => true)]
fn matrix_constructor(rows: usize, cols: usize, data: Vec<i32>) -> bool {
    Matrix::new(rows, cols, data).is_ok()
}
