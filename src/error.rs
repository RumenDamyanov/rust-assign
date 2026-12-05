use crate::Solver;
use std::fmt;

/// A matrix the solvers refuse to run, or a total that does not fit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Two rows have different lengths.
    Ragged {
        /// Row whose length differs from row 0.
        row: usize,
        /// Length of row 0.
        expected: usize,
        /// Length that was found.
        found: usize,
    },

    /// A side is longer than [`crate::MAX_DIMENSION`].
    TooLarge {
        /// The longer side.
        dimension: usize,
        /// Accepted maximum.
        limit: usize,
    },

    /// [`crate::Solver::Enumerate`] was asked for a matrix above [`crate::ENUMERATE_LIMIT`].
    EnumerateLimit {
        /// The longer side.
        size: usize,
        /// Accepted maximum.
        limit: usize,
    },

    /// A cost or an intermediate value does not fit in the working integers.
    CostOutOfRange,

    /// The sum of the chosen costs does not fit in the cost type.
    TotalOverflow,

    /// A solver stopped before producing an assignment.
    SearchLimit {
        /// Solver that stopped.
        solver: Solver,
    },
}

impl Error {
    /// Stable reason code for callers that match on text.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Ragged { .. } => "ragged",
            Self::TooLarge { .. } => "too_large",
            Self::EnumerateLimit { .. } => "enumerate_limit",
            Self::CostOutOfRange => "cost_out_of_range",
            Self::TotalOverflow => "total_overflow",
            Self::SearchLimit { .. } => "search_limit",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ragged {
                row,
                expected,
                found,
            } => write!(
                f,
                "row {row} has {found} columns; the matrix width is {expected}"
            ),
            Self::TooLarge { dimension, limit } => {
                write!(f, "a side has {dimension} entries; the limit is {limit}")
            }
            Self::EnumerateLimit { size, limit } => write!(
                f,
                "enumerate solves at most {limit} on a side; this matrix needs {size}"
            ),
            Self::CostOutOfRange => write!(
                f,
                "a cost or an intermediate value does not fit in the solver"
            ),
            Self::TotalOverflow => write!(f, "the total does not fit in the cost type"),
            Self::SearchLimit { solver } => {
                write!(f, "the {solver} solver stopped before an assignment")
            }
        }
    }
}

impl std::error::Error for Error {}
