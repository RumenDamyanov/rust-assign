use crate::auction::auction;
use crate::cost::Cost;
use crate::enumerate::enumerate;
use crate::error::Error;
use crate::greedy::{greedy_by_row, greedy_global};
use crate::hungarian::hungarian;
use crate::jonker::jonker_volgenant;
use crate::prepare::prepare;
use crate::types::{Assignment, Solver};
use crate::weight::Weight;
use crate::{ENUMERATE_LIMIT, MAX_DIMENSION, Objective};

enum Raw {
    Square(Vec<usize>),
    Rows(Vec<Option<usize>>),
}

/// Solve one assignment problem.
///
/// `costs` is a rectangular table. `None` from [`crate::Cost::cost`] forbids a
/// pair. The result uses the caller's row and column indexes and the caller's
/// cost values. Exact solvers agree on [`Assignment::total`]. Greedy solvers
/// follow their own rule and say so with [`Assignment::guarantee`].
pub fn solve<C>(
    costs: &C,
    objective: Objective,
    solver: Solver,
) -> Result<Assignment<C::Value>, Error>
where
    C: Cost + ?Sized,
{
    let (rows, cols) = costs.dimensions()?;
    if rows > MAX_DIMENSION || cols > MAX_DIMENSION {
        return Err(Error::TooLarge {
            dimension: rows.max(cols),
            limit: MAX_DIMENSION,
        });
    }
    if rows == 0 || cols == 0 {
        return Ok(empty(rows, cols, solver));
    }
    if solver == Solver::Enumerate && rows.max(cols) > ENUMERATE_LIMIT {
        return Err(Error::EnumerateLimit {
            size: rows.max(cols),
            limit: ENUMERATE_LIMIT,
        });
    }

    let prepared = prepare(costs, objective, rows, cols)?;
    let raw = match solver {
        Solver::Hungarian => Raw::Square(hungarian(&prepared.matrix, prepared.n)?),
        Solver::JonkerVolgenant => Raw::Square(jonker_volgenant(&prepared.matrix, prepared.n)?),
        Solver::Auction => Raw::Square(auction(&prepared.matrix, prepared.n)?),
        Solver::Enumerate => Raw::Square(enumerate(&prepared.matrix, prepared.n)?),
        Solver::Greedy => Raw::Rows(greedy_global(
            prepared.rows,
            prepared.cols,
            &prepared.original,
            &prepared.allowed,
            objective,
        )),
        Solver::GreedyByRow => Raw::Rows(greedy_by_row(
            prepared.rows,
            prepared.cols,
            &prepared.original,
            &prepared.allowed,
            objective,
        )),
    };
    if let Raw::Square(assign) = &raw {
        debug_assert!(is_permutation(assign));
    }
    finish(
        &prepared.original,
        &prepared.allowed,
        rows,
        cols,
        raw,
        solver,
    )
}

/// Minimize [`solve`] with the chosen solver.
pub fn minimize<C>(costs: &C, solver: Solver) -> Result<Assignment<C::Value>, Error>
where
    C: Cost + ?Sized,
{
    solve(costs, Objective::Minimize, solver)
}

/// Maximize [`solve`] with the chosen solver.
pub fn maximize<C>(costs: &C, solver: Solver) -> Result<Assignment<C::Value>, Error>
where
    C: Cost + ?Sized,
{
    solve(costs, Objective::Maximize, solver)
}

fn empty<T: Weight>(rows: usize, cols: usize, solver: Solver) -> Assignment<T> {
    Assignment::new(
        Vec::new(),
        vec![None; rows],
        vec![None; cols],
        T::zero(),
        (0..rows).collect(),
        (0..cols).collect(),
        solver,
    )
}

fn finish<T: Weight>(
    original: &[i128],
    allowed: &[bool],
    rows: usize,
    cols: usize,
    raw: Raw,
    solver: Solver,
) -> Result<Assignment<T>, Error> {
    let mut by_row = vec![None; rows];
    let mut by_col = vec![None; cols];

    let mut accept = |row: usize, col: usize| -> Result<(), Error> {
        if row >= rows || col >= cols || !allowed[row * cols + col] {
            return Ok(());
        }
        if by_row[row].is_some() || by_col[col].is_some() {
            return Err(Error::SearchLimit { solver });
        }
        by_row[row] = Some(col);
        by_col[col] = Some(row);
        Ok(())
    };

    match raw {
        Raw::Square(assign) => {
            for (row, col) in assign.into_iter().enumerate() {
                accept(row, col)?;
            }
        }
        Raw::Rows(assign) => {
            for (row, col) in assign.into_iter().enumerate() {
                if let Some(col) = col {
                    accept(row, col)?;
                }
            }
        }
    }

    let mut pairs = Vec::new();
    let mut total = 0i128;
    for (row, column) in by_row.iter().enumerate() {
        if let Some(col) = *column {
            pairs.push((row, col));
            total = total
                .checked_add(original[row * cols + col])
                .ok_or(Error::TotalOverflow)?;
        }
    }
    let total = T::try_from_i128(total).ok_or(Error::TotalOverflow)?;
    let unassigned_rows = (0..rows).filter(|&row| by_row[row].is_none()).collect();
    let unassigned_cols = (0..cols).filter(|&col| by_col[col].is_none()).collect();
    Ok(Assignment::new(
        pairs,
        by_row,
        by_col,
        total,
        unassigned_rows,
        unassigned_cols,
        solver,
    ))
}

fn is_permutation(assign: &[usize]) -> bool {
    let mut seen = vec![false; assign.len()];
    for &col in assign {
        if col >= assign.len() || seen[col] {
            return false;
        }
        seen[col] = true;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::{Raw, finish, is_permutation};
    use crate::error::Error;
    use crate::types::Solver;

    #[test]
    fn a_repeated_column_is_not_a_permutation() {
        assert!(is_permutation(&[1, 0]));
        assert!(!is_permutation(&[0, 0]));
        assert!(!is_permutation(&[2]));
    }

    #[test]
    fn a_duplicate_pair_is_rejected() {
        let error = finish::<i32>(
            &[1, 2, 3, 4],
            &[true; 4],
            2,
            2,
            Raw::Square(vec![0, 0]),
            Solver::Hungarian,
        )
        .unwrap_err();
        assert_eq!(
            error,
            Error::SearchLimit {
                solver: Solver::Hungarian
            }
        );
    }
}
