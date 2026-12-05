#![deny(missing_docs)]

//! Solvers for the linear assignment problem.
//!
//! Give the crate a rectangular cost table. It returns row–column pairs and the
//! total of those costs. A row can be a driver and a column a slot, or a
//! machine and a job. The crate does not store that meaning. One call is one
//! batch. The next batch is another call.
//!
//! [`Solver::Hungarian`] is the default exact method. [`Solver::JonkerVolgenant`]
//! and [`Solver::Auction`] return the same optimal total. [`Solver::Greedy`] and
//! [`Solver::GreedyByRow`] follow cheaper rules and can return a worse total.
//! [`Solver::Enumerate`] checks every permutation of a small table.
//!
//! This is an independent implementation of the published methods. It is not a
//! port of another library. Citations are in the crate README.
//!
//! # Example
//!
//! ```
//! use rumenx_assign::{solve, Objective, Solver};
//!
//! fn main() -> Result<(), rumenx_assign::Error> {
//!     let eta_seconds = [[8, 4, 7], [5, 9, 6], [6, 3, 5]];
//!     let assignment = solve(&eta_seconds, Objective::Minimize, Solver::Hungarian)?;
//!     assert_eq!(assignment.total(), 14);
//!     assert_eq!(assignment.pairs(), &[(0, 1), (1, 0), (2, 2)]);
//!     Ok(())
//! }
//! ```

mod auction;
mod cost;
mod enumerate;
mod error;
mod greedy;
mod hungarian;
mod jonker;
mod prepare;
mod solve;
mod types;
mod weight;

pub use cost::{Cost, CostFn, cost_fn};
pub use error::Error;
pub use solve::{maximize, minimize, solve};
pub use types::{Assignment, Guarantee, Objective, Solver};
pub use weight::Weight;

/// Largest number of rows or columns a solver will accept.
pub const MAX_DIMENSION: usize = 2_048;

/// Largest side [`Solver::Enumerate`] will accept.
///
/// The limit applies to the longer side, because enumeration pads the table to
/// a square.
pub const ENUMERATE_LIMIT: usize = 10;
