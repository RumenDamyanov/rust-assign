use crate::Objective;

/// Cheapest remaining pair, ties broken by smaller row and then smaller column.
pub(crate) fn greedy_global(
    rows: usize,
    cols: usize,
    original: &[i128],
    allowed: &[bool],
    objective: Objective,
) -> Vec<Option<usize>> {
    let mut cells = Vec::new();
    for row in 0..rows {
        for col in 0..cols {
            if allowed[row * cols + col] {
                cells.push((original[row * cols + col], row, col));
            }
        }
    }
    match objective {
        Objective::Minimize => cells.sort_unstable(),
        Objective::Maximize => cells.sort_by(|left, right| {
            right
                .0
                .cmp(&left.0)
                .then(left.1.cmp(&right.1))
                .then(left.2.cmp(&right.2))
        }),
    }

    let mut row_used = vec![false; rows];
    let mut col_used = vec![false; cols];
    let mut assign = vec![None; rows];
    for &(_cost, row, col) in &cells {
        if !row_used[row] && !col_used[col] {
            row_used[row] = true;
            col_used[col] = true;
            assign[row] = Some(col);
        }
    }
    assign
}

/// Each row, in index order, takes its best free column.
///
/// Ties take the smaller column index. Row order is the caller's priority.
pub(crate) fn greedy_by_row(
    rows: usize,
    cols: usize,
    original: &[i128],
    allowed: &[bool],
    objective: Objective,
) -> Vec<Option<usize>> {
    let mut col_used = vec![false; cols];
    let mut assign = vec![None; rows];
    for row in 0..rows {
        let mut best: Option<(i128, usize)> = None;
        for col in 0..cols {
            if col_used[col] || !allowed[row * cols + col] {
                continue;
            }
            let cost = original[row * cols + col];
            let replace = match (best, objective) {
                (None, _) => true,
                (Some((best_cost, best_col)), Objective::Minimize) => {
                    cost < best_cost || (cost == best_cost && col < best_col)
                }
                (Some((best_cost, best_col)), Objective::Maximize) => {
                    cost > best_cost || (cost == best_cost && col < best_col)
                }
            };
            if replace {
                best = Some((cost, col));
            }
        }
        if let Some((_, col)) = best {
            col_used[col] = true;
            assign[row] = Some(col);
        }
    }
    assign
}
