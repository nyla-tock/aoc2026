use crate::field::Field;
use std::convert::From;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use std::ops::{Add, Mul};

pub trait Matrix<T>: Clone + Debug + PartialEq + Mul + Add + From<Vec<Vec<T>>>
where
    T: Field,
{
    fn new(height: usize, width: usize) -> Self;
    fn identity(size: usize) -> Self;

    fn set(&mut self, y: usize, x: usize, elem: T);
    fn get(&self, y: usize, x: usize) -> T;
    fn approx_eq(&self, rhs: &Self) -> bool;

    fn checked_add(&self, rhs: &Self) -> Result<Self, MatrixError>;
    fn checked_mul(&self, rhs: &Self) -> Result<Self, MatrixError>;

    fn transpose(&self) -> Self;
    fn rref(&self) -> Self;

    fn inverse(&self) -> Result<Self, MatrixError>;
}

macro_rules! impl_op {
    ($op:ty, $for:ty, $ty: ty, $trait_method:ident, $called_method:ident) => {
        impl<T: Field, R: Borrow<$ty>> $op for $for {
            type Output = $ty;

            fn $trait_method(self, rhs: R) -> $ty {
                self.$called_method(rhs.borrow())
                    .unwrap_or_else(|e| panic!("{e}"))
            }
        }
    };
}

pub(crate) use impl_op;

#[derive(Debug)]
pub enum MatrixError {
    IncompatibleSizes {
        add: bool,
        lhs: (usize, usize),
        rhs: (usize, usize),
    },
    NotSquare {
        dimensions: (usize, usize),
    },
    Singular,
}

impl Display for MatrixError {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            MatrixError::IncompatibleSizes { add, lhs, rhs } => {
                write!(
                    f,
                    "can't {} a {lhs:?} matrix {} a {rhs:?} matrix",
                    if *add { "add" } else { "multiply" },
                    if *add { "to" } else { "by" },
                )
            }
            MatrixError::NotSquare { dimensions } => {
                write!(f, "can't invert a {dimensions:?} matrix")
            }
            MatrixError::Singular => write!(f, "matrix is singular"),
        }
    }
}

impl Error for MatrixError {}

macro_rules! shared_matrix_tests {
    ($ty:ty) => {
        #[cfg(test)]
        mod shared_matrix_tests {
            use super::*;
            use $crate::matrix::{Matrix, MatrixError};

            type T = $ty;

            #[test]
            fn create_empty() {
                let _ = T::new(2, 2);
            }

            #[test]
            fn get_set_ok() {
                let mut matrix = T::new(2, 2);

                assert_eq!(matrix.get(0, 0), 0.0);
                assert_eq!(matrix.get(0, 1), 0.0);
                assert_eq!(matrix.get(1, 0), 0.0);
                assert_eq!(matrix.get(1, 1), 0.0);

                matrix.set(0, 1, 1.0);
                assert_eq!(matrix.get(0, 0), 0.0);
                assert_eq!(matrix.get(0, 1), 1.0);
                assert_eq!(matrix.get(1, 0), 0.0);
                assert_eq!(matrix.get(1, 1), 0.0);
            }

            #[test]
            #[should_panic(expected = "index out of bounds")]
            fn get_oob() {
                let matrix = T::new(3, 2);

                // panic
                _ = matrix.get(2, 2);
            }

            #[test]
            #[should_panic(expected = "index out of bounds")]
            fn set_oob() {
                let mut matrix = T::new(3, 2);

                // panic
                matrix.set(2, 2, 1.0);
            }

            #[test]
            fn matrix_from() {
                let matrix = T::from(vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]]);

                assert_eq!(matrix.get(0, 0), 1.0);
                assert_eq!(matrix.get(0, 1), 2.0);
                assert_eq!(matrix.get(1, 0), 3.0);
                assert_eq!(matrix.get(1, 1), 4.0);
                assert_eq!(matrix.get(2, 0), 5.0);
                assert_eq!(matrix.get(2, 1), 6.0);
            }

            #[test]
            fn matrix_from_uneven() {
                let original = T::from(vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0]]);
                let target = T::from(vec![vec![1.0, 2.0], vec![4.0, 5.0]]);

                assert!(original.approx_eq(&target));
            }

            #[test]
            fn matrix_identity() {
                let size_zero = T::identity(0);
                let target = T::new(0, 0);
                assert_eq!(size_zero, target);

                let size_one = T::identity(1);
                let target = T::from(vec![vec![1.0]]);
                assert_eq!(size_one, target);

                let size_two = T::identity(2);
                let target = T::from(vec![vec![1.0, 0.0], vec![0.0, 1.0]]);
                assert_eq!(size_two, target);
            }

            #[test]
            fn approx_equal_addition() {
                let original_lhs: T = T::from(vec![vec![0.0, 0.0], vec![1.0, 1.0]]);
                let original_rhs: T = T::from(vec![vec![0.0, 1.0], vec![0.0, 2.0]]);
                let target: T = T::from(vec![vec![0.0, 1.0], vec![1.0, 3.0]]);

                println!("lhs is{:?}", &original_lhs);
                println!("rhs is{:?}", &original_rhs);
                println!("sum is{:?}", &original_lhs + &original_rhs);

                println!("target is{:?}", &target);

                assert!((original_lhs + original_rhs).approx_eq(&target));
            }

            #[test]
            fn approx_equal_different() {
                let original: T = T::from(vec![vec![0.0, 0.0], vec![1.0, 0.0]]);
                let target: T = T::from(vec![vec![0.0, 1.0], vec![1.0, 1.0]]);

                assert!(!original.approx_eq(&target));
                assert!(!target.approx_eq(&original));
            }

            #[test]
            fn approx_equal_explicit_zero() {
                let mut original = T::new(1, 3);
                original.set(0, 0, 0.0);
                original.set(0, 2, 1.0);
                let target: T = T::from(vec![vec![0.0, 0.0, 1.0]]);

                assert!(original.approx_eq(&target));
                assert!(target.approx_eq(&original));
            }

            #[test]
            fn multiplication_valid() {
                let lhs: T = T::from(vec![
                    vec![1.0, 0.0, 2.0, 0.0],
                    vec![0.0, 0.0, 0.0, 0.0],
                    vec![0.0, 3.0, 0.0, -1.0],
                ]);
                let rhs: T = T::from(vec![
                    vec![2.0, 0.0, 1.0],
                    vec![0.0, 0.0, 0.0],
                    vec![-1.0, 0.0, 1.0],
                    vec![1.0, 0.0, 6.0],
                ]);
                let target: T = T::from(vec![
                    vec![0.0, 0.0, 3.0],
                    vec![0.0, 0.0, 0.0],
                    vec![-1.0, 0.0, -6.0],
                ]);

                assert!(lhs.checked_mul(&rhs).unwrap().approx_eq(&target));
                assert!((lhs * rhs).approx_eq(&target));
            }

            #[test]
            fn multiplication_checked_invalid() {
                let lhs: T = T::from(vec![vec![0.0, 1.0, 0.0], vec![0.0, 0.0, 0.0]]);
                let rhs: T = T::from(vec![vec![0.0, 0.0, 2.0], vec![0.0, 3.0, 0.0]]);

                assert!(lhs.checked_mul(&rhs).is_err());
            }

            #[test]
            #[should_panic(expected = "can't multiply")]
            fn multiplication_unchecked_invalid() {
                let lhs: T = T::from(vec![vec![0.0, 1.0, 0.0], vec![0.0, 0.0, 0.0]]);
                let rhs: T = T::from(vec![vec![0.0, 0.0, 2.0], vec![0.0, 3.0, 0.0]]);

                _ = lhs * rhs;
            }

            #[test]
            fn addition_valid() {
                let lhs: T = T::from(vec![vec![0.0, 1.0, 0.0, 1.0]]);
                let rhs: T = T::from(vec![vec![0.0, 0.0, 1.0, 1.0]]);
                let target: T = T::from(vec![vec![0.0, 1.0, 1.0, 2.0]]);

                println!("lhs is {:?}", &lhs);
                println!("rhs is {:?}", &rhs);
                println!("sum is {:?}", &lhs + &rhs);
                println!("target is {:?}", &target);

                assert!(lhs.checked_add(&rhs).unwrap().approx_eq(&target));
                assert!((lhs + rhs).approx_eq(&target));
            }

            #[test]
            fn addition_rhs_remaining() {
                let lhs: T = T::from(vec![vec![1.0, 0.0, 0.0], vec![0.0, 0.0, 0.0]]);
                let rhs: T = T::from(vec![vec![0.0, 1.0, 1.0], vec![0.0, 2.0, 0.0]]);
                let target: T = T::from(vec![vec![1.0, 1.0, 1.0], vec![0.0, 2.0, 0.0]]);

                assert_eq!(lhs + rhs, target);
            }

            #[test]
            fn addition_cancellation() {
                let lhs: T = T::from(vec![vec![1.0, 2.0]]);
                let rhs: T = T::from(vec![vec![-1.0, 0.0]]);
                let target: T = T::from(vec![vec![0.0, 2.0]]);

                assert!((lhs + rhs).approx_eq(&target));
            }

            #[test]
            fn addition_checked_invalid() {
                let lhs: T = T::from(vec![vec![0.0, 1.0], vec![0.0, 1.0]]);
                let rhs: T = T::from(vec![vec![0.0, 0.0]]);

                assert!(lhs.checked_add(&rhs).is_err());
            }

            #[test]
            #[should_panic(expected = "can't add")]
            fn addition_unchecked_invalid() {
                let lhs: T = T::from(vec![vec![0.0, 1.0], vec![0.0, 1.0]]);
                let rhs: T = T::from(vec![vec![0.0, 0.0]]);

                _ = lhs + rhs;
            }

            #[test]
            fn transpose() {
                let original: T = T::from(vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]);
                let target: T = T::from(vec![vec![1.0, 4.0], vec![2.0, 5.0], vec![3.0, 6.0]]);

                assert!(original.transpose().approx_eq(&target));
            }

            #[test]
            fn rref_wide() {
                let original: T = T::from(vec![
                    vec![0.0, 0.0, 2.0, 4.0, 0.0],
                    vec![0.0, 1.0, 0.0, 3.0, 0.0],
                    vec![0.0, 2.0, 1.0, 8.0, 1.0],
                ]);
                let target: T = T::from(vec![
                    vec![0.0, 1.0, 0.0, 3.0, 0.0],
                    vec![0.0, 0.0, 1.0, 2.0, 0.0],
                    vec![0.0, 0.0, 0.0, 0.0, 1.0],
                ]);

                println!("Original is {:?}", original);
                println!("Original after rref is {:?}", original.rref());
                println!("Target is {:?}", target);
                assert!(original.rref().approx_eq(&target));
            }

            #[test]
            fn rref_tall() {
                let original: T = T::from(vec![
                    vec![0.0, 0.0, 3.0],
                    vec![0.0, 0.0, 0.0],
                    vec![2.0, 4.0, 0.0],
                    vec![1.0, 2.0, 1.0],
                ]);
                let target: T = T::from(vec![
                    vec![1.0, 2.0, 0.0],
                    vec![0.0, 0.0, 1.0],
                    vec![0.0, 0.0, 0.0],
                    vec![0.0, 0.0, 0.0],
                ]);

                assert!(original.rref().approx_eq(&target));
            }

            #[test]
            fn linearly_dependent() {
                let original: T = T::from(vec![
                    vec![0.0, 2.0, -1.0],
                    vec![3.0, 0.0, 3.0],
                    vec![3.0, 4.0, 1.0],
                ]);
                let target: T = T::from(vec![
                    vec![1.0, 0.0, 1.0],
                    vec![0.0, 1.0, -0.5],
                    vec![0.0, 0.0, 0.0],
                ]);

                assert!(original.rref().approx_eq(&target));
            }

            #[test]
            fn inverse_valid() {
                let original: T = T::from(vec![
                    vec![0.0, 0.0, 2.0],
                    vec![1.0, 0.0, 0.0],
                    vec![0.0, 4.0, 1.0],
                ]);
                let target: T = T::from(vec![
                    vec![0.0, 1.0, 0.0],
                    vec![-0.125, 0.0, 0.25],
                    vec![0.5, 0.0, 0.0],
                ]);

                assert!(original.inverse().unwrap().approx_eq(&target));
            }

            #[test]
            fn inverse_not_square() {
                let original: T = T::from(vec![vec![0.0, 1.0], vec![0.0, 0.0], vec![2.0, 0.0]]);

                assert!(matches!(
                    original.inverse(),
                    Err(MatrixError::NotSquare { dimensions: (3, 2) })
                ));
            }

            #[test]
            fn inverse_singular() {
                let original: T = T::from(vec![
                    vec![0.0, 1.0, 2.0],
                    vec![0.0, 3.0, 4.0],
                    vec![0.0, 5.0, 6.0],
                ]);

                assert!(matches!(original.inverse(), Err(MatrixError::Singular)));
            }
        }
    };
}

macro_rules! shared_matrix_bench {
    ($ty:ty) => {
        #[cfg(test)]
        mod benches {
            use super::*;
            use test::{Bencher, black_box};

            use $crate::matrix::Matrix;

            type T = $ty;

            fn upper_bidiagonal_matrix(size: usize, generator: fn(usize, usize) -> f64) -> T {
                let mut matrix = T::new(size, size);
                for i in 0..size {
                    matrix.set(i, i, generator(i, i));
                    if i != size - 1 {
                        matrix.set(i, i + 1, generator(i, i + 1));
                    }
                }

                matrix
            }

            fn lower_bidiagonal_matrix(size: usize, generator: fn(usize, usize) -> f64) -> T {
                let mut matrix = T::new(size, size);
                for i in 0..size {
                    matrix.set(i, i, generator(i, i));
                    if i != 0 {
                        matrix.set(i, i - 1, generator(i, i - 1));
                    }
                }

                matrix
            }

            #[bench]
            fn matrix_addition_tiny(b: &mut Bencher) {
                const SIZE: usize = 10;
                let lhs = upper_bidiagonal_matrix(SIZE, |x, y| (x * y) as f64 + 1.0);
                let rhs = lower_bidiagonal_matrix(SIZE, |x, y| (x * y) as f64 - 1.0);

                b.iter(|| black_box(&lhs) + black_box(&rhs));
            }

            #[bench]
            fn matrix_addition_small(b: &mut Bencher) {
                const SIZE: usize = 100;
                let lhs = upper_bidiagonal_matrix(SIZE, |x, y| (x * y) as f64 + 1.0);
                let rhs = lower_bidiagonal_matrix(SIZE, |x, y| (x * y) as f64 - 1.0);

                b.iter(|| black_box(&lhs) + black_box(&rhs));
            }

            #[bench]
            fn matrix_addition_large(b: &mut Bencher) {
                const SIZE: usize = 500;
                let lhs = upper_bidiagonal_matrix(SIZE, |x, y| (x * y) as f64 + 1.0);
                let rhs = lower_bidiagonal_matrix(SIZE, |x, y| (x * y) as f64 - 1.0);

                b.iter(|| black_box(&lhs) + black_box(&rhs));
            }
        }
    };
}

pub(crate) use shared_matrix_bench;
pub(crate) use shared_matrix_tests;
