#[derive(Debug, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    values: Vec<Vec<f64>>,
}

impl FromIterator<Vec<f64>> for Matrix {
    fn from_iter<T: IntoIterator<Item = Vec<f64>>>(iter: T) -> Self {
        let values = iter.into_iter().collect::<Vec<_>>();
        let rows = values.len();
        let cols = values.first().unwrap().len();
        assert!(values.iter().all(|row| row.len() == cols));
        Self { rows, cols, values }
    }
}

impl Matrix {
    pub const EPSILON: f64 = 1e-9;

    pub fn iter(&self) -> impl Iterator<Item = &Vec<f64>> {
        self.values.iter()
    }

    pub fn rref(&mut self, n: usize) {
        let mut row = 0;

        for col in 0..n {
            if row == self.rows {
                break;
            }

            let pivot = (row..self.rows)
                .max_by_key(|&r| self.values[r][col].abs().to_bits())
                .unwrap();
            if self.values[pivot][col].abs() < Self::EPSILON {
                continue;
            }
            self.values.swap(row, pivot);

            let divisor = self.values[row][col];
            for value in &mut self.values[row][col..] {
                *value /= divisor;
            }

            for r in 0..self.rows {
                if r == row {
                    continue;
                }
                let factor = self.values[r][col];
                if factor.abs() < Self::EPSILON {
                    continue;
                }
                for c in col..self.cols {
                    self.values[r][c] -= factor * self.values[row][c];
                }
            }

            row += 1;
        }
    }
}
