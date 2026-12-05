use crate::Solver;
use crate::error::Error;

/// Bertsekas auction with epsilon scaling.
///
/// Costs are integers. The final epsilon is 1 on values scaled by `n + 1`,
/// which makes the assignment optimal for those integers.
pub(crate) fn auction(cost: &[i128], n: usize) -> Result<Vec<usize>, Error> {
    if n == 0 {
        return Ok(Vec::new());
    }
    if n == 1 {
        return Ok(vec![0]);
    }

    let scale = i128::try_from(n + 1).map_err(|_| Error::CostOutOfRange)?;
    let mut benefit = Vec::with_capacity(n * n);
    for &value in cost {
        benefit.push(value.checked_mul(-scale).ok_or(Error::CostOutOfRange)?);
    }

    let max_benefit = benefit.iter().copied().max().unwrap_or(0);
    let min_benefit = benefit.iter().copied().min().unwrap_or(0);
    let mut epsilon = max_benefit
        .checked_sub(min_benefit)
        .ok_or(Error::CostOutOfRange)?
        .max(1);
    let mut price = vec![0i128; n];
    let cap = n
        .saturating_mul(n)
        .saturating_mul(n)
        .saturating_mul(200)
        .saturating_add(10_000);
    let mut steps = 0usize;

    loop {
        let mut owner = vec![usize::MAX; n];
        let mut column_of_row = vec![usize::MAX; n];
        let mut unassigned = vec![true; n];

        while let Some(row) = unassigned.iter().position(|&free| free) {
            steps += 1;
            if steps > cap {
                return Err(Error::SearchLimit {
                    solver: Solver::Auction,
                });
            }

            let mut best_column = 0usize;
            let mut best_value = sub(benefit[row * n], price[0])?;
            let mut second_value = 0i128;
            let mut second_set = false;
            for column in 1..n {
                let value = sub(benefit[row * n + column], price[column])?;
                if value > best_value || (value == best_value && column < best_column) {
                    second_value = best_value;
                    second_set = true;
                    best_value = value;
                    best_column = column;
                } else if !second_set || value > second_value {
                    second_value = value;
                    second_set = true;
                }
            }
            if !second_set {
                return Err(Error::SearchLimit {
                    solver: Solver::Auction,
                });
            }

            let increment = best_value
                .checked_sub(second_value)
                .and_then(|gap| gap.checked_add(epsilon))
                .ok_or(Error::CostOutOfRange)?;
            price[best_column] = price[best_column]
                .checked_add(increment)
                .ok_or(Error::CostOutOfRange)?;

            let previous = owner[best_column];
            if previous != usize::MAX {
                unassigned[previous] = true;
                column_of_row[previous] = usize::MAX;
            }
            owner[best_column] = row;
            column_of_row[row] = best_column;
            unassigned[row] = false;
        }

        if column_of_row.contains(&usize::MAX) {
            return Err(Error::SearchLimit {
                solver: Solver::Auction,
            });
        }
        if epsilon == 1 {
            return Ok(column_of_row);
        }
        epsilon = (epsilon / 4).max(1);
    }
}

fn sub(left: i128, right: i128) -> Result<i128, Error> {
    left.checked_sub(right).ok_or(Error::CostOutOfRange)
}

#[cfg(test)]
mod tests {
    use super::auction;

    #[test]
    fn an_empty_square_assigns_nothing() {
        assert!(auction(&[], 0).unwrap().is_empty());
    }
}
