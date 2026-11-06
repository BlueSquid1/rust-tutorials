pub struct Dimensions {
    pub rows: usize,
    pub cols: usize,
}

pub struct Matrix {
    data: Vec<Vec<i32>>,
}

impl Matrix {
    pub fn new(dims: Dimensions) -> Self {
        return Self {
            data: vec![vec![1; dims.cols]; dims.rows],
        };
    }

    pub fn display(&self) {
        for row in &self.data {
            // Note methods for Vector and &Vector have different into_iter() implementations.
            // into_iter() for Vector returns T while &Vector return &T.
            for col in row {
                print!("{col} ");
            }
            println!();
        }
    }

    pub fn rows(&self) -> usize {
        return self.data.len();
    }

    pub fn cols(&self) -> usize {
        let Some(cols) = self.data.get(0) else {
            return 0;
        };
        return cols.len();
    }

    pub fn add(&mut self, other: &Matrix) {
        if self.rows() != other.rows() {
            panic!("rows don't match");
        }
        if self.cols() != other.cols() {
            panic!("cols don't match");
        }
        for row_num in 0..self.rows() {
            for col_num in 0..self.cols() {
                let slot = self
                    .data
                    .get_mut(row_num)
                    .unwrap()
                    .get_mut(col_num)
                    .unwrap();

                *slot += other.data.get(row_num).unwrap().get(col_num).unwrap();
            }
        }
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut i32> {
        return self.data.get_mut(row)?.get_mut(col);
    }
}

// Only builds this module on a `cargo test`
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_size() {
        let mat = Matrix::new(Dimensions { rows: 2, cols: 3 });
        // This unit test can access private elements because of the `use super::*;`
        let rows = mat.data.len();
        assert!(rows == 2, "expected 2 rows but got: {rows}");

        let cols = mat.data.get(0).unwrap().len();
        assert!(cols == 3, "expected 3 rows but got: {cols}");
    }
}
