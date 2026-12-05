use rumenx_assign::{Objective, Solver, solve};

#[test]
fn exact_solvers_share_a_total_on_random_tables() {
    let mut rng = Lcg(0xA5A5_1234_F00D_u64);
    for _ in 0..30 {
        let rows = rng.below(5) + 1;
        let cols = rng.below(5) + 1;
        let mut table = vec![vec![None; cols]; rows];
        for row in &mut table {
            for cell in row {
                if rng.below(5) != 0 {
                    *cell = Some(rng.between(-12, 18));
                }
            }
        }
        let objective = if rng.below(2) == 0 {
            Objective::Minimize
        } else {
            Objective::Maximize
        };
        let solvers = if rows.max(cols) <= 5 {
            vec![
                Solver::Hungarian,
                Solver::JonkerVolgenant,
                Solver::Auction,
                Solver::Enumerate,
            ]
        } else {
            vec![Solver::Hungarian, Solver::JonkerVolgenant, Solver::Auction]
        };
        let mut expected = None;
        for solver in solvers {
            let assignment = solve(&table, objective, solver).unwrap_or_else(|error| {
                panic!("{solver} {objective:?} {table:?}: {error}");
            });
            for &(row, col) in assignment.pairs() {
                assert!(table[row][col].is_some());
            }
            let recomputed = assignment
                .pairs()
                .iter()
                .map(|&(row, col)| table[row][col].unwrap())
                .sum::<i32>();
            assert_eq!(assignment.total(), recomputed);
            match expected {
                None => expected = Some(assignment.total()),
                Some(total) => assert_eq!(assignment.total(), total, "{solver}"),
            }
        }
    }
}

#[test]
fn larger_dense_tables_keep_the_hungarian_total() {
    let mut rng = Lcg(99);
    for size in [8usize, 12] {
        let table: Vec<Vec<i32>> = (0..size)
            .map(|_| (0..size).map(|_| rng.between(-5, 30)).collect())
            .collect();
        let hungarian = solve(&table, Objective::Minimize, Solver::Hungarian).unwrap();
        let jonker = solve(&table, Objective::Minimize, Solver::JonkerVolgenant).unwrap();
        let auction = solve(&table, Objective::Minimize, Solver::Auction).unwrap();
        assert_eq!(jonker.total(), hungarian.total());
        assert_eq!(auction.total(), hungarian.total());
    }
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.0
    }

    fn below(&mut self, span: u64) -> usize {
        (self.next() % span) as usize
    }

    fn between(&mut self, low: i32, high: i32) -> i32 {
        let span = u64::try_from(high - low).unwrap_or(1);
        low + (self.next() % span) as i32
    }
}
