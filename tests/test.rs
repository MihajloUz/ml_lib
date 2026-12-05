use test_case::test_case;
use ml_lib::matrix::Matrix;

#[test_case(2, 3, vec![1, 1, 1, 1, 1, 1] => true)]
#[test_case(3, 3, vec![1, 2, 3, 4, 5, 6, 7, 8, 9] => true)]
#[test_case(1, 1, vec![1] => true)]
#[test_case(0, 3, vec![] => true)]
fn matrix_constructor_true(rows: usize, cols: usize, data: Vec<i32>) -> bool {
    Matrix::new(rows, cols, data).is_ok()
}

#[test_case(2, 3, vec![1, 1, 1, 1, 1] => false)]
#[test_case(3, 3, vec![5, 6, 7, 8, 9] => false)]
#[test_case(1, 1, vec![1, 0] => false)]
#[test_case(0, 0, vec![1] => false)]
fn matrix_constructor_false(rows: usize, cols: usize, data: Vec<i32>) -> bool {
    Matrix::new(rows, cols, data).is_ok()
}

