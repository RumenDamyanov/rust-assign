use crate::error::Error;
use crate::weight::Weight;
use std::marker::PhantomData;

/// A rectangular table of optional costs.
///
/// `None` is a forbidden pair. The solvers never require a forbidden pair when
/// another feasible pair is available, and a forbidden pair is left out of the
/// result.
///
/// `solve` asks for [`Self::dimensions`] once, then calls [`Self::cost`] only
/// with coordinates inside that shape.
pub trait Cost {
    /// Cost type stored in the table.
    type Value: Weight;

    /// Row count and column count.
    fn dimensions(&self) -> Result<(usize, usize), Error>;

    /// Cost of one pair, or `None` when the pair is forbidden.
    fn cost(&self, row: usize, col: usize) -> Option<Self::Value>;
}

impl<C> Cost for &C
where
    C: Cost + ?Sized,
{
    type Value = C::Value;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        (*self).dimensions()
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        (*self).cost(row, col)
    }
}

fn dimensions_of(
    row_count: usize,
    len_at: impl Fn(usize) -> usize,
) -> Result<(usize, usize), Error> {
    if row_count == 0 {
        return Ok((0, 0));
    }
    let cols = len_at(0);
    for row in 1..row_count {
        let found = len_at(row);
        if found != cols {
            return Err(Error::Ragged {
                row,
                expected: cols,
                found,
            });
        }
    }
    Ok((row_count, cols))
}

impl<T: Weight> Cost for Vec<Vec<T>> {
    type Value = T;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        dimensions_of(self.len(), |row| self[row].len())
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        Some(self[row][col])
    }
}

impl<T: Weight> Cost for [Vec<T>] {
    type Value = T;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        dimensions_of(self.len(), |row| self[row].len())
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        Some(self[row][col])
    }
}

impl<T: Weight> Cost for Vec<Vec<Option<T>>> {
    type Value = T;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        dimensions_of(self.len(), |row| self[row].len())
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        self[row][col]
    }
}

impl<T: Weight> Cost for [Vec<Option<T>>] {
    type Value = T;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        dimensions_of(self.len(), |row| self[row].len())
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        self[row][col]
    }
}

impl<T: Weight, const ROWS: usize, const COLS: usize> Cost for [[T; COLS]; ROWS] {
    type Value = T;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        Ok((ROWS, COLS))
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        Some(self[row][col])
    }
}

impl<T: Weight, const ROWS: usize, const COLS: usize> Cost for [[Option<T>; COLS]; ROWS] {
    type Value = T;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        Ok((ROWS, COLS))
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        self[row][col]
    }
}

/// Cost table backed by a function.
///
/// Build one with [`cost_fn`] when the cost depends on data the caller already
/// holds, such as two coordinate lists, and a dense `Vec` is unnecessary.
pub struct CostFn<T, F> {
    rows: usize,
    cols: usize,
    function: F,
    _value: PhantomData<T>,
}

/// Build a [`CostFn`] with a fixed shape.
///
/// `function` is called for each in-range pair. Return `None` to forbid that pair.
pub fn cost_fn<T, F>(rows: usize, cols: usize, function: F) -> CostFn<T, F>
where
    T: Weight,
    F: Fn(usize, usize) -> Option<T>,
{
    CostFn {
        rows,
        cols,
        function,
        _value: PhantomData,
    }
}

impl<T, F> Cost for CostFn<T, F>
where
    T: Weight,
    F: Fn(usize, usize) -> Option<T>,
{
    type Value = T;

    fn dimensions(&self) -> Result<(usize, usize), Error> {
        Ok((self.rows, self.cols))
    }

    fn cost(&self, row: usize, col: usize) -> Option<Self::Value> {
        (self.function)(row, col)
    }
}
