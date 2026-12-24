//! Plans in `.tasks/<slug>.plan.json` of the user's projects: reading, checks, starting steps.

pub mod check_cli;
pub mod check_model;
pub mod checks;
pub mod continue_step;
pub mod graph;
pub mod instructions;
pub mod instructions_glossary;
pub mod instructions_skills;
pub mod limits;
pub mod list;
pub mod load;
pub mod markers;
pub mod model;
pub mod orchestrator;
pub mod orchestrator_args;
pub mod prompt;
pub mod repos;
pub mod skill_checks;
pub mod start;
pub mod task;
pub mod watcher;

#[cfg(test)]
mod continue_switch_tests;

pub use checks::{check_plan, check_switches};
pub use list::list_plans;
pub use load::load_plan;
pub use model::{Plan, PlanStep};
pub use skill_checks::check_skills;
pub use start::can_start;
pub use watcher::{plan_dirs, PlanSink, PlanWatcher};
