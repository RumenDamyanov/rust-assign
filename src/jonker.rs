use crate::Solver;
use crate::error::Error;

const NONE: usize = usize::MAX;

/// Jonker–Volgenant shortest augmenting paths, including the initialization passes.
pub(crate) fn jonker_volgenant(cost: &[i128], n: usize) -> Result<Vec<usize>, Error> {
    if n == 0 {
        return Ok(Vec::new());
    }

    let mut column_price = vec![0i128; n];
    let mut row_column = vec![NONE; n];
    let mut column_row = vec![NONE; n];
    let mut minimum_count = vec![0usize; n];

    for column in (0..n).rev() {
        let mut best_row = 0usize;
        let mut best = cost[column];
        for row in 1..n {
            let value = cost[row * n + column];
            if value < best || (value == best && row < best_row) {
                best = value;
                best_row = row;
            }
        }
        column_price[column] = best;
        minimum_count[best_row] += 1;
        if row_column[best_row] == NONE {
            row_column[best_row] = column;
            column_row[column] = best_row;
        }
    }

    if n >= 2 {
        for row in 0..n {
            if minimum_count[row] != 1 || row_column[row] == NONE {
                continue;
            }
            let column = row_column[row];
            let mut delta = i128::MAX;
            for other in 0..n {
                if other == column {
                    continue;
                }
                let reduced = sub(cost[row * n + other], column_price[other])?;
                if reduced < delta {
                    delta = reduced;
                }
            }
            column_price[column] = sub(column_price[column], delta)?;
        }
        row_reduction(cost, n, &mut column_price, &mut row_column, &mut column_row)?;
    }

    for row in 0..n {
        if row_column[row] == NONE {
            augment(
                cost,
                n,
                &mut column_price,
                &mut row_column,
                &mut column_row,
                row,
            )?;
        }
    }

    row_column
        .into_iter()
        .map(|column| {
            if column == NONE {
                Err(Error::SearchLimit {
                    solver: Solver::JonkerVolgenant,
                })
            } else {
                Ok(column)
            }
        })
        .collect()
}

fn row_reduction(
    cost: &[i128],
    n: usize,
    column_price: &mut [i128],
    row_column: &mut [usize],
    column_row: &mut [usize],
) -> Result<(), Error> {
    let mut free: Vec<usize> = (0..n).filter(|&row| row_column[row] == NONE).collect();
    for _pass in 0..2 {
        let mut bids = 0usize;
        let index = 0usize;
        while index < free.len() && bids < 2 * n {
            bids += 1;
            let row = free[index];
            let (first, first_cost, second, second_cost) = two_best(cost, column_price, n, row)?;
            let tight = first_cost < second_cost;
            let mut take = first;
            if !tight && column_row[first] != NONE {
                take = second;
            }
            if tight {
                let gap = sub(second_cost, first_cost)?;
                column_price[first] = sub(column_price[first], gap)?;
                take = first;
            }

            let previous = column_row[take];
            if previous != NONE {
                row_column[previous] = NONE;
            }
            row_column[row] = take;
            column_row[take] = row;

            if previous == NONE {
                free.remove(index);
            } else if tight {
                free[index] = previous;
            } else {
                free.remove(index);
                free.push(previous);
            }
        }
    }
    Ok(())
}

fn two_best(
    cost: &[i128],
    column_price: &[i128],
    n: usize,
    row: usize,
) -> Result<(usize, i128, usize, i128), Error> {
    let mut first = 0usize;
    let mut first_cost = sub(cost[row * n], column_price[0])?;
    let mut second = 1usize;
    let mut second_cost = sub(cost[row * n + 1], column_price[1])?;
    if second_cost < first_cost || (second_cost == first_cost && second < first) {
        std::mem::swap(&mut first, &mut second);
        std::mem::swap(&mut first_cost, &mut second_cost);
    }
    for column in 2..n {
        let reduced = sub(cost[row * n + column], column_price[column])?;
        if reduced < first_cost || (reduced == first_cost && column < first) {
            second = first;
            second_cost = first_cost;
            first = column;
            first_cost = reduced;
        } else if reduced < second_cost || (reduced == second_cost && column < second) {
            second = column;
            second_cost = reduced;
        }
    }
    Ok((first, first_cost, second, second_cost))
}

fn augment(
    cost: &[i128],
    n: usize,
    column_price: &mut [i128],
    row_column: &mut [usize],
    column_row: &mut [usize],
    free_row: usize,
) -> Result<(), Error> {
    let mut distance = vec![0i128; n];
    for column in 0..n {
        distance[column] = sub(cost[free_row * n + column], column_price[column])?;
    }
    let mut predecessor = vec![free_row; n];
    let mut in_tree = vec![false; n];
    let mut ready = vec![false; n];
    let mut ready_columns = Vec::new();
    let mut end = NONE;
    let mut guard = 0usize;

    loop {
        guard += 1;
        if guard > n * n + 5 {
            return Err(Error::SearchLimit {
                solver: Solver::JonkerVolgenant,
            });
        }

        let level = if ready_columns.is_empty() {
            let level = distance
                .iter()
                .enumerate()
                .filter(|(column, _)| !in_tree[*column])
                .map(|(_, value)| *value)
                .min()
                .ok_or(Error::SearchLimit {
                    solver: Solver::JonkerVolgenant,
                })?;
            for column in 0..n {
                if !in_tree[column] && distance[column] == level {
                    ready[column] = true;
                    ready_columns.push(column);
                }
            }
            level
        } else {
            distance[ready_columns[0]]
        };

        if let Some(column) = ready_columns
            .iter()
            .copied()
            .filter(|&column| column_row[column] == NONE)
            .min()
        {
            end = column;
            break;
        }

        ready_columns.sort_unstable();
        let column = ready_columns.remove(0);
        ready[column] = false;
        in_tree[column] = true;
        let row = column_row[column];
        let reduced_here = sub(cost[row * n + column], column_price[column])?;
        let mut stop = false;
        for other in 0..n {
            if in_tree[other] || ready[other] {
                continue;
            }
            let reduced_other = sub(cost[row * n + other], column_price[other])?;
            let candidate = sub(add(distance[column], reduced_other)?, reduced_here)?;
            if candidate < distance[other] {
                distance[other] = candidate;
                predecessor[other] = row;
                if candidate == level {
                    if column_row[other] == NONE {
                        end = other;
                        stop = true;
                        break;
                    }
                    ready[other] = true;
                    ready_columns.push(other);
                }
            }
        }
        if stop {
            break;
        }
    }

    if end == NONE {
        return Err(Error::SearchLimit {
            solver: Solver::JonkerVolgenant,
        });
    }

    let final_level = distance[end];
    for column in 0..n {
        if in_tree[column] {
            column_price[column] = add(column_price[column], sub(distance[column], final_level)?)?;
        }
    }

    let mut column = end;
    loop {
        let row = predecessor[column];
        column_row[column] = row;
        let previous = row_column[row];
        row_column[row] = column;
        if row == free_row {
            break;
        }
        if previous == NONE {
            return Err(Error::SearchLimit {
                solver: Solver::JonkerVolgenant,
            });
        }
        column = previous;
    }
    Ok(())
}

fn sub(left: i128, right: i128) -> Result<i128, Error> {
    left.checked_sub(right).ok_or(Error::CostOutOfRange)
}

fn add(left: i128, right: i128) -> Result<i128, Error> {
    left.checked_add(right).ok_or(Error::CostOutOfRange)
}

#[cfg(test)]
mod tests {
    use super::jonker_volgenant;

    #[test]
    fn an_empty_square_assigns_nothing() {
        assert!(jonker_volgenant(&[], 0).unwrap().is_empty());
    }
}
