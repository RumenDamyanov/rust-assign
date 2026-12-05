use crate::ENUMERATE_LIMIT;
use crate::Solver;
use crate::error::Error;

/// Every permutation of the square. The first optimum in lexicographic order is kept.
pub(crate) fn enumerate(cost: &[i128], n: usize) -> Result<Vec<usize>, Error> {
    if n > ENUMERATE_LIMIT {
        return Err(Error::EnumerateLimit {
            size: n,
            limit: ENUMERATE_LIMIT,
        });
    }

    let mut search = Search {
        cost,
        n,
        remaining: (0..n).collect(),
        assign: vec![0; n],
        best: vec![0; n],
        best_cost: i128::MAX,
        found: false,
    };
    search.walk(0)?;
    if !search.found {
        return Err(Error::SearchLimit {
            solver: Solver::Enumerate,
        });
    }
    Ok(search.best)
}

struct Search<'a> {
    cost: &'a [i128],
    n: usize,
    remaining: Vec<usize>,
    assign: Vec<usize>,
    best: Vec<usize>,
    best_cost: i128,
    found: bool,
}

impl Search<'_> {
    fn walk(&mut self, row: usize) -> Result<(), Error> {
        if row == self.n {
            let mut sum = 0i128;
            for (index, &column) in self.assign.iter().enumerate().take(self.n) {
                sum = sum
                    .checked_add(self.cost[index * self.n + column])
                    .ok_or(Error::CostOutOfRange)?;
            }
            if !self.found || sum < self.best_cost {
                self.best_cost = sum;
                self.best.copy_from_slice(&self.assign);
                self.found = true;
            }
            return Ok(());
        }

        for index in 0..self.remaining.len() {
            let column = self.remaining.remove(index);
            self.assign[row] = column;
            self.walk(row + 1)?;
            self.remaining.insert(index, column);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::enumerate;
    use crate::ENUMERATE_LIMIT;
    use crate::error::Error;

    #[test]
    fn a_long_side_is_refused_before_any_permutation() {
        let error = enumerate(&[], ENUMERATE_LIMIT + 1).unwrap_err();
        assert_eq!(
            error,
            Error::EnumerateLimit {
                size: ENUMERATE_LIMIT + 1,
                limit: ENUMERATE_LIMIT,
            }
        );
    }
}
