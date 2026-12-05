use crate::Solver;
use crate::error::Error;

const INF: i128 = i128::MAX / 4;

/// Kuhn–Munkres in the O(n³) dual-potential form.
pub(crate) fn hungarian(cost: &[i128], n: usize) -> Result<Vec<usize>, Error> {
    if n == 0 {
        return Ok(Vec::new());
    }

    let mut row_potential = vec![0i128; n + 1];
    let mut column_potential = vec![0i128; n + 1];
    let mut column_row = vec![0usize; n + 1];
    let mut predecessor = vec![0usize; n + 1];

    for row in 1..=n {
        column_row[0] = row;
        let mut column = 0usize;
        let mut slack = vec![INF; n + 1];
        let mut used = vec![false; n + 1];

        loop {
            used[column] = true;
            let current_row = column_row[column];
            let mut delta = INF;
            let mut next_column = 0usize;

            for candidate in 1..=n {
                if used[candidate] {
                    continue;
                }
                let cell = cost[(current_row - 1) * n + (candidate - 1)];
                let reduced = cell
                    .checked_sub(row_potential[current_row])
                    .and_then(|value| value.checked_sub(column_potential[candidate]))
                    .ok_or(Error::CostOutOfRange)?;
                if reduced < slack[candidate] {
                    slack[candidate] = reduced;
                    predecessor[candidate] = column;
                }
                if slack[candidate] < delta {
                    delta = slack[candidate];
                    next_column = candidate;
                }
            }

            for index in 0..=n {
                if used[index] {
                    let matched_row = column_row[index];
                    row_potential[matched_row] = row_potential[matched_row]
                        .checked_add(delta)
                        .ok_or(Error::CostOutOfRange)?;
                    column_potential[index] = column_potential[index]
                        .checked_sub(delta)
                        .ok_or(Error::CostOutOfRange)?;
                } else {
                    slack[index] = slack[index]
                        .checked_sub(delta)
                        .ok_or(Error::CostOutOfRange)?;
                }
            }

            column = next_column;
            if column_row[column] == 0 {
                break;
            }
        }

        loop {
            let previous = predecessor[column];
            column_row[column] = column_row[previous];
            column = previous;
            if column == 0 {
                break;
            }
        }
    }

    let mut row_to_column = vec![0usize; n];
    for (column, &row) in column_row.iter().enumerate().skip(1) {
        if row == 0 || row > n {
            return Err(Error::SearchLimit {
                solver: Solver::Hungarian,
            });
        }
        row_to_column[row - 1] = column - 1;
    }
    Ok(row_to_column)
}

#[cfg(test)]
mod tests {
    use super::hungarian;

    #[test]
    fn an_empty_square_assigns_nothing() {
        assert!(hungarian(&[], 0).unwrap().is_empty());
    }
}
