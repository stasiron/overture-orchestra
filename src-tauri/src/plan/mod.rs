//! Plans in `.tasks/TODO-*.md` of the user's projects: reading, checks, starting steps.

pub mod model;
pub mod parser;

pub use model::{Plan, PlanStep};
pub use parser::parse_plan;
