use std::fmt;

/// Whether the total should be as small or as large as possible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Objective {
    /// Choose the assignment with the smallest total.
    #[default]
    Minimize,
    /// Choose the assignment with the largest total.
    Maximize,
}

/// Which rule produces the assignment.
///
/// Exact solvers agree on the total. When several assignments share that
/// total, each solver keeps its own deterministic pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Solver {
    /// Minimum total, Kuhn–Munkres in its O(n³) form. This is the default.
    #[default]
    Hungarian,
    /// Minimum total, Jonker–Volgenant shortest augmenting paths.
    JonkerVolgenant,
    /// Minimum total, Bertsekas auction with epsilon scaling.
    Auction,
    /// Cheapest remaining pair, one pair at a time.
    Greedy,
    /// Each row, in order, takes its best free column.
    GreedyByRow,
    /// Every permutation of a small square. This is the test oracle.
    Enumerate,
}

impl Solver {
    /// Every solver, in the order a comparison example should run them.
    pub const ALL: [Self; 6] = [
        Self::Hungarian,
        Self::JonkerVolgenant,
        Self::Auction,
        Self::Greedy,
        Self::GreedyByRow,
        Self::Enumerate,
    ];

    /// `true` when the solver returns a best total for its objective.
    pub const fn is_exact(self) -> bool {
        matches!(
            self,
            Self::Hungarian | Self::JonkerVolgenant | Self::Auction | Self::Enumerate
        )
    }

    /// Whether the total is optimal or only the result of a greedy rule.
    pub const fn guarantee(self) -> Guarantee {
        if self.is_exact() {
            Guarantee::Optimal
        } else {
            Guarantee::Heuristic
        }
    }

    /// Short name used in errors and logs.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hungarian => "Hungarian",
            Self::JonkerVolgenant => "Jonker-Volgenant",
            Self::Auction => "auction",
            Self::Greedy => "greedy",
            Self::GreedyByRow => "greedy by row",
            Self::Enumerate => "enumerate",
        }
    }
}

impl fmt::Display for Solver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// What [`crate::Assignment::total`] promises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guarantee {
    /// The total is the best possible for the objective.
    Optimal,
    /// The total follows the greedy rule. A smaller, or larger, total may exist.
    Heuristic,
}

impl fmt::Display for Guarantee {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Optimal => "optimal",
            Self::Heuristic => "heuristic",
        })
    }
}

/// Pairs chosen for one cost table.
///
/// Rows and columns keep the caller's meaning. A driver-balancing cycle is one
/// call: the caller builds the table, reads these pairs, and applies them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment<T> {
    pairs: Vec<(usize, usize)>,
    by_row: Vec<Option<usize>>,
    by_col: Vec<Option<usize>>,
    total: T,
    unassigned_rows: Vec<usize>,
    unassigned_cols: Vec<usize>,
    guarantee: Guarantee,
    solver: Solver,
}

impl<T> Assignment<T> {
    pub(crate) fn new(
        pairs: Vec<(usize, usize)>,
        by_row: Vec<Option<usize>>,
        by_col: Vec<Option<usize>>,
        total: T,
        unassigned_rows: Vec<usize>,
        unassigned_cols: Vec<usize>,
        solver: Solver,
    ) -> Self {
        Self {
            pairs,
            by_row,
            by_col,
            total,
            unassigned_rows,
            unassigned_cols,
            guarantee: solver.guarantee(),
            solver,
        }
    }

    /// Chosen pairs as `(row, column)`, sorted by row.
    pub fn pairs(&self) -> &[(usize, usize)] {
        &self.pairs
    }

    /// Sum of the original costs of [`Self::pairs`].
    ///
    /// The sum uses the numbers the caller stored. A maximized table reports
    /// that larger sum, and an empty assignment reports zero.
    pub fn total(&self) -> T
    where
        T: Copy,
    {
        self.total
    }

    /// Column assigned to `row`, when that row was used.
    pub fn column_for(&self, row: usize) -> Option<usize> {
        self.by_row.get(row).copied().flatten()
    }

    /// Row assigned to `column`, when that column was used.
    pub fn row_for(&self, column: usize) -> Option<usize> {
        self.by_col.get(column).copied().flatten()
    }

    /// Rows that received no column.
    pub fn unassigned_rows(&self) -> &[usize] {
        &self.unassigned_rows
    }

    /// Columns that received no row.
    pub fn unassigned_cols(&self) -> &[usize] {
        &self.unassigned_cols
    }

    /// Whether [`Self::total`] is an optimum or a greedy result.
    pub fn guarantee(&self) -> Guarantee {
        self.guarantee
    }

    /// Solver that produced this assignment.
    pub fn solver(&self) -> Solver {
        self.solver
    }

    /// Number of pairs.
    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    /// `true` when nothing was paired.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}
