use rumenx_assign::{
    Cost, ENUMERATE_LIMIT, Error, MAX_DIMENSION, Objective, Solver, Weight, cost_fn, maximize,
    minimize, solve,
};

fn totals_agree<C>(costs: &C, objective: Objective) -> C::Value
where
    C: Cost + ?Sized,
{
    let exact = [
        Solver::Hungarian,
        Solver::JonkerVolgenant,
        Solver::Auction,
        Solver::Enumerate,
    ];
    let mut expected = None;
    for solver in exact {
        let assignment = solve(costs, objective, solver).unwrap_or_else(|error| {
            panic!("{solver} failed: {error}");
        });
        let recomputed = assignment
            .pairs()
            .iter()
            .map(|&(row, col)| costs.cost(row, col).unwrap().to_i128().unwrap())
            .sum::<i128>();
        assert_eq!(
            assignment.total().to_i128().unwrap(),
            recomputed,
            "{solver}"
        );
        assert_eq!(assignment.guarantee().to_string(), "optimal");
        match expected {
            None => expected = Some(assignment.total()),
            Some(total) => assert_eq!(assignment.total(), total, "{solver}"),
        }
    }
    expected.unwrap()
}

#[test]
fn driver_balancing_hungarian_beats_greedy() {
    let eta = [[8, 4, 7], [5, 9, 6], [6, 3, 5]];
    assert_eq!(totals_agree(&eta, Objective::Minimize), 14);
    let optimal = minimize(&eta, Solver::Hungarian).unwrap();
    assert_eq!(optimal.pairs(), &[(0, 1), (1, 0), (2, 2)]);

    let greedy = minimize(&eta, Solver::Greedy).unwrap();
    assert_eq!(greedy.total(), 15);
    assert_eq!(greedy.pairs(), &[(0, 2), (1, 0), (2, 1)]);
    assert_eq!(greedy.guarantee().to_string(), "heuristic");
    assert_eq!(minimize(&eta, Solver::GreedyByRow).unwrap().total(), 14);
}

#[test]
fn greedy_pair_rule_can_miss_the_optimum() {
    let costs = [[1, 2], [2, 100]];
    assert_eq!(totals_agree(&costs, Objective::Minimize), 4);
    let greedy = minimize(&costs, Solver::Greedy).unwrap();
    let by_row = minimize(&costs, Solver::GreedyByRow).unwrap();
    assert_eq!(greedy.total(), 101);
    assert_eq!(by_row.total(), 101);
    assert_eq!(greedy.pairs(), &[(0, 0), (1, 1)]);
}

#[test]
fn greedy_rules_differ_on_a_rectangular_table() {
    let costs = [[4, 1], [3, 2], [5, 0]];
    assert_eq!(minimize(&costs, Solver::Greedy).unwrap().total(), 3);
    assert_eq!(minimize(&costs, Solver::GreedyByRow).unwrap().total(), 4);
    assert_eq!(totals_agree(&costs, Objective::Minimize), 3);
}

#[test]
fn courier_forbidden_pairs_stay_unused() {
    let orders = [
        [Some(10), None, Some(12)],
        [Some(7), Some(9), Some(8)],
        [Some(15), Some(6), Some(11)],
    ];
    let assignment = minimize(&orders, Solver::Hungarian).unwrap();
    assert_eq!(assignment.total(), 24);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 2), (2, 1)]);
    assert!(
        assignment
            .pairs()
            .iter()
            .all(|&(row, col)| orders[row][col].is_some())
    );
    assert_eq!(
        minimize(&orders, Solver::JonkerVolgenant).unwrap().total(),
        24
    );
    assert_eq!(minimize(&orders, Solver::Auction).unwrap().total(), 24);
}

#[test]
fn taxi_requests_outnumber_cars() {
    let eta = [[4, 8, 6], [9, 3, 7]];
    let assignment = minimize(&eta, Solver::Hungarian).unwrap();
    assert_eq!(assignment.total(), 7);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 1)]);
    assert_eq!(assignment.unassigned_rows(), &[] as &[usize]);
    assert_eq!(assignment.unassigned_cols(), &[2]);
    assert_eq!(assignment.column_for(0), Some(0));
    assert_eq!(assignment.row_for(2), None);
}

#[test]
fn shift_preferences_are_maximized() {
    let score = [[9, 2, 7], [4, 8, 3], [6, 5, 8]];
    let assignment = maximize(&score, Solver::Hungarian).unwrap();
    assert_eq!(assignment.total(), 25);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 1), (2, 2)]);
    assert_eq!(maximize(&score, Solver::Auction).unwrap().total(), 25);
    assert_eq!(maximize(&score, Solver::Enumerate).unwrap().total(), 25);
}

#[test]
fn machine_jobs_match_the_classic_total() {
    let costs = [
        [82, 83, 69, 92],
        [77, 37, 49, 92],
        [11, 69, 5, 86],
        [8, 9, 98, 23],
    ];
    let assignment = minimize(&costs, Solver::default()).unwrap();
    assert_eq!(assignment.solver(), Solver::Hungarian);
    assert_eq!(assignment.total(), 140);
    assert_eq!(assignment.pairs(), &[(0, 2), (1, 1), (2, 0), (3, 3)]);
    assert_eq!(assignment.len(), 4);
}

#[test]
fn clinic_rooms_leave_one_doctor_unassigned() {
    let overtime = [[12, 30], [18, 10], [25, 8]];
    let assignment = minimize(&overtime, Solver::JonkerVolgenant).unwrap();
    assert_eq!(assignment.total(), 20);
    assert_eq!(assignment.pairs(), &[(0, 0), (2, 1)]);
    assert_eq!(assignment.unassigned_rows(), &[1]);
}

#[test]
fn warehouse_aisles_use_the_identity_assignment() {
    let distance = [[4, 9, 2], [8, 3, 7], [6, 5, 1]];
    assert_eq!(minimize(&distance, Solver::Auction).unwrap().total(), 8);
    assert_eq!(
        minimize(&distance, Solver::Auction).unwrap().pairs(),
        &[(0, 0), (1, 1), (2, 2)]
    );
}

#[test]
fn negative_costs_minimize_and_maximize() {
    let costs = [[-5, 1], [0, -2]];
    assert_eq!(minimize(&costs, Solver::Hungarian).unwrap().total(), -7);
    assert_eq!(
        minimize(&costs, Solver::Hungarian).unwrap().pairs(),
        &[(0, 0), (1, 1)]
    );
    assert_eq!(maximize(&costs, Solver::Auction).unwrap().total(), 1);
    assert_eq!(
        maximize(&costs, Solver::JonkerVolgenant).unwrap().pairs(),
        &[(0, 1), (1, 0)]
    );
}

#[test]
fn empty_and_single_cell_tables() {
    let empty: Vec<Vec<i32>> = Vec::new();
    let assignment = minimize(&empty, Solver::Greedy).unwrap();
    assert!(assignment.is_empty());
    assert_eq!(assignment.total(), 0);

    let no_columns = vec![Vec::<i32>::new(), Vec::new()];
    let assignment = minimize(&no_columns, Solver::Hungarian).unwrap();
    assert_eq!(assignment.unassigned_rows(), &[0, 1]);
    assert_eq!(assignment.total(), 0);

    let one = [[7]];
    assert_eq!(
        minimize(&one, Solver::Enumerate).unwrap().pairs(),
        &[(0, 0)]
    );
    assert_eq!(minimize(&one, Solver::Enumerate).unwrap().total(), 7);
}

#[test]
fn all_forbidden_pairs_assign_nothing() {
    let blocked = [[None::<i32>, None], [None, None]];
    let assignment = minimize(&blocked, Solver::Hungarian).unwrap();
    assert!(assignment.is_empty());
    assert_eq!(assignment.unassigned_rows(), &[0, 1]);
    assert_eq!(assignment.unassigned_cols(), &[0, 1]);
    assert_eq!(assignment.total(), 0);
}

#[test]
fn cost_function_reads_coordinates() {
    let drivers = [(0i32, 0i32), (10, 2)];
    let slots = [(1i32, 0i32), (9, 3), (4, 4)];
    let costs = cost_fn(drivers.len(), slots.len(), |driver, slot| {
        let (x0, y0) = drivers[driver];
        let (x1, y1) = slots[slot];
        Some((x0 - x1).abs() + (y0 - y1).abs())
    });
    let assignment = minimize(&costs, Solver::Hungarian).unwrap();
    assert_eq!(assignment.total(), 3);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 1)]);
    assert_eq!(assignment.unassigned_cols(), &[2]);
}

#[test]
fn ragged_matrix_is_rejected() {
    let rows = vec![vec![1, 2], vec![3]];
    let error = minimize(&rows, Solver::Hungarian).unwrap_err();
    assert_eq!(
        error,
        Error::Ragged {
            row: 1,
            expected: 2,
            found: 1
        }
    );
    assert_eq!(error.reason(), "ragged");
}

#[test]
fn enumerate_refuses_a_long_side_and_hungarian_still_solves_it() {
    let mut rows = vec![vec![5i32]; 11];
    rows[4][0] = 1;
    let error = minimize(&rows, Solver::Enumerate).unwrap_err();
    assert_eq!(
        error,
        Error::EnumerateLimit {
            size: 11,
            limit: ENUMERATE_LIMIT
        }
    );
    let assignment = minimize(&rows, Solver::Hungarian).unwrap();
    assert_eq!(assignment.pairs(), &[(4, 0)]);
    assert_eq!(assignment.total(), 1);
    assert_eq!(minimize(&rows, Solver::JonkerVolgenant).unwrap().total(), 1);
}

#[test]
fn dimension_limit_is_checked_before_allocation() {
    let costs = cost_fn(MAX_DIMENSION + 1, 1, |_, _| Some(1i32));
    let error = minimize(&costs, Solver::Greedy).unwrap_err();
    assert_eq!(
        error,
        Error::TooLarge {
            dimension: MAX_DIMENSION + 1,
            limit: MAX_DIMENSION
        }
    );
    assert_eq!(error.reason(), "too_large");
}

#[test]
fn tied_enumerate_keeps_the_lexicographic_pairs() {
    let costs = [[1, 1], [1, 1]];
    let assignment = minimize(&costs, Solver::Enumerate).unwrap();
    assert_eq!(assignment.total(), 2);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 1)]);
}

#[test]
fn reviewer_seniority_uses_row_order() {
    let fit = [[3, 5, 9], [8, 7, 6], [9, 2, 1]];
    let optimal = maximize(&fit, Solver::Hungarian).unwrap();
    assert_eq!(optimal.total(), 25);
    assert_eq!(optimal.pairs(), &[(0, 2), (1, 1), (2, 0)]);
    let by_row = maximize(&fit, Solver::GreedyByRow).unwrap();
    assert_eq!(by_row.total(), 19);
    assert_eq!(by_row.pairs(), &[(0, 2), (1, 0), (2, 1)]);
}

#[test]
fn every_solver_name_is_stable() {
    let names = [
        "Hungarian",
        "Jonker-Volgenant",
        "auction",
        "greedy",
        "greedy by row",
        "enumerate",
    ];
    for (solver, name) in Solver::ALL.into_iter().zip(names) {
        assert_eq!(solver.name(), name);
        assert_eq!(solver.to_string(), name);
    }
}

#[test]
fn every_error_explains_itself() {
    let errors = [
        Error::Ragged {
            row: 1,
            expected: 2,
            found: 1,
        },
        Error::TooLarge {
            dimension: 9,
            limit: 8,
        },
        Error::EnumerateLimit {
            size: 11,
            limit: 10,
        },
        Error::CostOutOfRange,
        Error::TotalOverflow,
        Error::SearchLimit {
            solver: Solver::Auction,
        },
    ];
    let reasons = [
        "ragged",
        "too_large",
        "enumerate_limit",
        "cost_out_of_range",
        "total_overflow",
        "search_limit",
    ];
    for (error, reason) in errors.iter().zip(reasons) {
        assert_eq!(error.reason(), reason);
        assert!(!error.to_string().is_empty());
    }
    assert!(errors[0].to_string().contains("row 1"));
    assert!(errors[5].to_string().contains("auction"));
}

#[test]
fn slice_and_reference_tables_solve() {
    let rows = vec![vec![4, 1], vec![2, 3]];
    let from_slice = minimize(rows.as_slice(), Solver::Hungarian).unwrap();
    assert_eq!(from_slice.total(), 3);

    let optional = vec![vec![Some(4), None], vec![Some(8), Some(2)]];
    let from_optional = minimize(optional.as_slice(), Solver::Greedy).unwrap();
    assert_eq!(from_optional.pairs(), &[(0, 0), (1, 1)]);

    let square = [[1, 2], [3, 0]];
    let from_ref = minimize(&&square, Solver::JonkerVolgenant).unwrap();
    assert_eq!(from_ref.total(), 1);
}

#[test]
fn greedy_maximize_breaks_cost_ties_by_index() {
    let scores = [[5, 5], [1, 9]];
    let greedy = maximize(&scores, Solver::Greedy).unwrap();
    assert_eq!(greedy.total(), 14);
    assert_eq!(greedy.pairs(), &[(0, 0), (1, 1)]);
}

#[test]
fn a_cost_near_the_top_of_i128_is_rejected() {
    let costs = [[i128::MAX / 8]];
    let error = minimize(&costs, Solver::Hungarian).unwrap_err();
    assert_eq!(error, Error::CostOutOfRange);
    assert_eq!(error.reason(), "cost_out_of_range");
}

#[test]
fn unsigned_totals_overflow_cleanly() {
    let costs = [[200u8, 200], [200, 200]];
    let error = minimize(&costs, Solver::Hungarian).unwrap_err();
    assert_eq!(error, Error::TotalOverflow);
    assert_eq!(error.reason(), "total_overflow");
}
