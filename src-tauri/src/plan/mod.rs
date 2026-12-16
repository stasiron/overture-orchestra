//! Plans in `.tasks/TODO-*.md` of the user's projects: reading, checks, starting steps.

pub mod checks;
pub mod instructions;
pub mod limits;
pub mod list;
pub mod model;
pub mod orchestrator;
pub mod parser;
pub mod start;
pub mod task;
pub mod watcher;

pub use checks::check_plan;
pub use list::list_plans;
pub use model::{Plan, PlanStep};
pub use parser::parse_plan;
pub use start::can_start;
pub use watcher::{plan_dirs, PlanSink, PlanWatcher};
