//! Plans in `.tasks/TODO-*.md` of the user's projects: reading, checks, starting steps.

pub mod checks;
pub mod model;
pub mod parser;
pub mod start;

pub use checks::check_plan;
pub use model::{Plan, PlanStep};
pub use parser::parse_plan;
pub use start::can_start;
