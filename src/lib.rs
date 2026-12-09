//! Binary Search Tree: Word Frequency Analyzer (Rust version).
//!
//! You work in `src/bst.rs` (and optionally `src/bst_bonus.rs`).
//! Everything in `src/checks/` is the pre-written test runner and experiments.

#[cfg(not(feature = "solution"))]
pub mod bst;
#[cfg(feature = "solution")]
#[path = "../instructor/bst_solution.rs"]
pub mod bst;

#[cfg(not(feature = "solution"))]
pub mod bst_bonus;
#[cfg(feature = "solution")]
#[path = "../instructor/bst_bonus_solution.rs"]
pub mod bst_bonus;

pub mod checks;
