Plan: add src/number.rs from the task text, adapt Error calls to src/error.rs, export from lib.rs, run cargo test for number module and clippy on it.
- turn4: Error has no public invalid/no_result; use crate::error::{invalid,no_value}. Fraction already re-exported by uncertain.rs.
- turn8: wrote number.rs, lib.rs edits, CHANGELOG.d and baseline.d parts. next: cargo test
- turn9: unit tests pass (4). next: doctest, clippy, fmt
