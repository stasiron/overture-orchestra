//! Manual-check marks the human sets in 2O; kept in `<app_local_data_dir>/checks.json`, never in a repo.

mod store;
#[cfg(test)]
mod store_tests;

pub use store::{mark, read_all, CheckError, CheckMark, FILE};
