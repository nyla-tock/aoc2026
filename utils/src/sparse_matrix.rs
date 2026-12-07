use crate::field::Field;
use crate::matrix::{Matrix, MatrixError, impl_op, shared_matrix_bench, shared_matrix_tests};
use std::borrow::Borrow;
use std::ops::{Add, Mul};

// Optimized specifically for the types of matrices seen in PDEs
// Every row should have at least one non-zero element
#[derive(Clone, Debug, PartialEq)]
pub struct SparseMatrix<T> {
    data: Vec<Vec<(usize, T)>>,
    height: usize,
    width: usize,
}

impl<T> SparseMatrix<T>
where
    T: Field,
{
    fn get_row(&self, row: usize) -> Self {
        SparseMatrix {
            data: vec![self.data[row].clone()],
            height: 1,
            width: self.width,
        }
    }
}

impl<T> From<Vec<Vec<T>>> for SparseMatrix<T>
where
    T: Field,
{
    fn from(value: Vec<Vec<T>>) -> Self {
        let mut value = value;
        let width = value
            .iter()
            .map(|v| v.len())
            .min()
            .unwrap_or(Default::default());

        let height = value.len();

        value.iter_mut().for_each(|v| v.resize(width, T::ZERO));

        let value = value
            .into_iter()
            .map(|v| {
                v.into_iter()
                    .enumerate()
                    .filter(|(_, e)| !e.approx_eq(&T::ZERO))
                    .collect::<Vec<(usize, T)>>()
            })
            .collect::<Vec<Vec<(usize, T)>>>();

        Self {
            data: value,
            height,
            width,
        }
    }
}

impl<T> Matrix<T> for SparseMatrix<T>
where
    T: Field,
{
    fn new(height: usize, width: usize) -> Self {
        SparseMatrix {
            data: vec![Vec::new(); height],
            height: height,
            width: width,
        }
    }

    fn identity(size: usize) -> Self {
        SparseMatrix {
            data: (0..size).map(|i| vec![(i, T::ONE)]).collect(),
            height: size,
            width: size,
        }
    }

    fn set(&mut self, y: usize, x: usize, elem: T) {
        if x >= self.width {
            // guaranteed to cause a panic
            _ = self.data[0][x]
        }
        match self.data[y].binary_search_by_key(&x, |&(col, _)| col) {
            Ok(i) => {
                if elem.is_negligible() {
                    _ = self.data[y].remove(i)
                } else {
                    self.data[y][i] = (x, elem)
                }
            }
            Err(i) => {
                if !elem.is_negligible() {
                    self.data[y].insert(i, (x, elem))
                }
            }
        }
    }

    fn get(&self, y: usize, x: usize) -> T {
        if x >= self.width {
            // guaranteed to cause a panic
            _ = self.data[0][x]
        }
        match self.data[y].binary_search_by_key(&x, |&(col, _)| col) {
            Ok(i) => self.data[y][i].1,
            Err(_) => T::ZERO,
        }
    }
    fn approx_eq(&self, rhs: &Self) -> bool {
        if self.width != rhs.width || self.height != rhs.height {
            return false;
        }

        self.data.iter().zip(rhs.data.iter()).all(|(v1, v2)| {
            v1.len() == v2.len()
                && v1
                    .iter()
                    .zip(v2.iter())
                    .all(|(i1, i2)| i1.0 == i2.0 && i1.1.approx_eq(&i2.1))
        })
    }

    // TODO: optimize to create new buffer and do a swap
    fn checked_add(&self, rhs: &Self) -> Result<Self, MatrixError> {
        if self.width != rhs.width || self.height != rhs.height {
            return Err(MatrixError::IncompatibleSizes {
                add: true,
                lhs: (self.height, self.width),
                rhs: (rhs.height, rhs.width),
            });
        }

        let mut output = self.clone();

        for (v_self, v_rhs) in output.data.iter_mut().zip(rhs.data.iter()) {
            let mut i_self = 0;
            let mut i_rhs = 0;
            while i_self < v_self.len() && i_rhs < v_rhs.len() {
                if v_self[i_self].0 == v_rhs[i_rhs].0 {
                    v_self[i_self].1 += v_rhs[i_rhs].1;
                    if v_self[i_self].1.is_negligible() {
                        _ = v_self.remove(i_self);
                    } else {
                        i_self += 1;
                    }
                    i_rhs += 1;
                } else if v_self[i_self].0 < v_rhs[i_rhs].0 {
                    i_self += 1;
                } else {
                    v_self.insert(i_self, v_rhs[i_rhs]);
                    i_self += 1;
                    i_rhs += 1
                }
            }
            while i_rhs < v_rhs.len() {
                v_self.push(v_rhs[i_rhs]);
                i_rhs += 1;
            }
        }

        Ok(output)
    }

    fn checked_mul(&self, rhs: &Self) -> Result<Self, MatrixError> {
        if self.width != rhs.height {
            return Err(MatrixError::IncompatibleSizes {
                add: false,
                lhs: (self.height, self.width),
                rhs: (rhs.height, rhs.width),
            });
        }

        let mut output = SparseMatrix::new(self.height, rhs.width);

        // accessing rows is faster in this data structure
        let rhs = rhs.transpose();

        for y in 0..output.height {
            for x in 0..output.width {
                let mut dot_product: T = T::ZERO;
                let v_self = &self.data[y];
                let v_rhs = &rhs.data[x];
                let mut i_self = 0;
                let mut i_rhs = 0;
                while i_self < v_self.len() && i_rhs < v_rhs.len() {
                    if v_self[i_self].0 == v_rhs[i_rhs].0 {
                        dot_product += v_self[i_self].1 * v_rhs[i_rhs].1;
                        i_self += 1;
                        i_rhs += 1;
                    } else if v_self[i_self].0 < v_rhs[i_rhs].0 {
                        i_self += 1;
                    } else {
                        i_rhs += 1;
                    }
                }

                if !dot_product.approx_eq(&T::ZERO) {
                    output.set(y, x, dot_product);
                }
            }
        }

        Ok(output)
    }

    fn transpose(&self) -> Self {
        let mut output: SparseMatrix<T> = Matrix::new(self.width, self.height);

        for (y, v) in self.data.iter().enumerate() {
            for (x, e) in v.iter() {
                output.set(*x, y, *e);
            }
        }

        output
    }

    // Can definitely be optimized, I just don't feel like it
    fn rref(&self) -> Self {
        let mut output = self.clone();

        let mut column = 0;
        let mut rank = 0;

        while column < output.width {
            let first_nonzero: Option<usize> = (rank..output.height)
                .find(|&y| !output.data[y].is_empty() && output.data[y][0].0 == column);

            let first_nonzero = match first_nonzero {
                Some(c) => c,
                None => {
                    column += 1;
                    continue;
                }
            };

            if first_nonzero != rank {
                // row swap
                let [r1, r2] = output.data[..]
                    .get_disjoint_mut([first_nonzero, rank])
                    .unwrap();
                std::mem::swap(r1, r2);
            }

            // scale row so pivot is one
            let pivot = output.get(rank, column);
            output.data[rank].iter_mut().for_each(|(_, x)| *x /= pivot);

            for y in 0..output.height {
                if rank == y {
                    continue;
                }

                let scalar = output.get(y, column);
                if scalar.is_negligible() {
                    continue;
                }
                let mut scaled_row = output.get_row(rank);
                scaled_row.data[0]
                    .iter_mut()
                    .for_each(|(_, x)| *x *= -scalar);

                let new_row = output.get_row(y) + scaled_row;

                output.data[y] = new_row.data[0].clone();
                output.set(y, column, T::ZERO);
            }

            rank += 1;
            column += 1;
        }

        output
    }

    fn inverse(&self) -> Result<Self, MatrixError> {
        if self.height != self.width {
            return Err(MatrixError::NotSquare {
                dimensions: (self.height, self.width),
            });
        }
        let size = self.height;

        let mut wide_matrix: SparseMatrix<T> = SparseMatrix::new(size, size * 2);

        for y in 0..size {
            for (x, e) in self.data[y].iter() {
                wide_matrix.set(y, *x, *e);
            }
        }
        for i in 0..size {
            wide_matrix.set(i, size + i, T::ONE);
        }

        wide_matrix = wide_matrix.rref();

        if wide_matrix.get(size - 1, size - 1).approx_eq(&T::ZERO) {
            return Err(MatrixError::Singular);
        }

        let mut output: SparseMatrix<T> = SparseMatrix::new(size, size);

        for y in 0..size {
            for (x, e) in wide_matrix.data[y].iter() {
                if *x < size {
                    continue;
                }
                output.set(y, *x - size, *e);
            }
        }

        Ok(output)
    }
}

impl_op!(Mul<R>, SparseMatrix<T>, SparseMatrix<T>, mul, checked_mul);
impl_op!(Mul<R>, &SparseMatrix<T>, SparseMatrix<T>, mul, checked_mul);

impl_op!(Add<R>, SparseMatrix<T>, SparseMatrix<T>, add, checked_add);
impl_op!(Add<R>, &SparseMatrix<T>, SparseMatrix<T>, add, checked_add);

shared_matrix_tests!(SparseMatrix<f64>);
shared_matrix_bench!(SparseMatrix<f64>);
