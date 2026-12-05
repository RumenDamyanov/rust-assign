use crate::Objective;
use crate::cost::Cost;
use crate::error::Error;
use crate::weight::Weight;

pub(crate) struct Prepared {
    pub rows: usize,
    pub cols: usize,
    pub original: Vec<i128>,
    pub allowed: Vec<bool>,
    pub matrix: Vec<i128>,
    pub n: usize,
}

/// Square minimization matrix with zero-cost padding and a sentinel for forbidden pairs.
///
/// Finite costs are shifted so the stored values are non-negative. The reported
/// total still uses `original`, so the shift stays inside the solver.
pub(crate) fn prepare<C>(
    costs: &C,
    objective: Objective,
    rows: usize,
    cols: usize,
) -> Result<Prepared, Error>
where
    C: Cost + ?Sized,
{
    let n = rows.max(cols);
    let mut original = vec![0i128; rows * cols];
    let mut allowed = vec![false; rows * cols];
    let mut working = vec![None; rows * cols];
    let mut min_cost = i128::MAX;
    let mut max_cost = i128::MIN;
    let mut any = false;

    for row in 0..rows {
        for col in 0..cols {
            let Some(value) = costs.cost(row, col) else {
                continue;
            };
            let raw = value.to_i128().ok_or(Error::CostOutOfRange)?;
            let minimized = match objective {
                Objective::Minimize => raw,
                Objective::Maximize => raw.checked_neg().ok_or(Error::CostOutOfRange)?,
            };
            let index = row * cols + col;
            original[index] = raw;
            allowed[index] = true;
            working[index] = Some(minimized);
            min_cost = min_cost.min(minimized);
            max_cost = max_cost.max(minimized);
            any = true;
        }
    }

    let shift = if any { min_cost.min(0) } else { 0 };
    let max_stored = if any {
        max_cost.checked_sub(shift).ok_or(Error::CostOutOfRange)?
    } else {
        0
    };
    let n_i = i128::try_from(n).map_err(|_| Error::CostOutOfRange)?;
    let sentinel = max_stored
        .checked_mul(n_i)
        .and_then(|value| value.checked_add(1))
        .ok_or(Error::CostOutOfRange)?;
    if sentinel >= i128::MAX / 16 {
        return Err(Error::CostOutOfRange);
    }

    let mut matrix = vec![0i128; n * n];
    for row in 0..n {
        for col in 0..n {
            matrix[row * n + col] = if row < rows && col < cols {
                match working[row * cols + col] {
                    Some(minimized) => minimized.checked_sub(shift).ok_or(Error::CostOutOfRange)?,
                    None => sentinel,
                }
            } else {
                0
            };
        }
    }

    Ok(Prepared {
        rows,
        cols,
        original,
        allowed,
        matrix,
        n,
    })
}
