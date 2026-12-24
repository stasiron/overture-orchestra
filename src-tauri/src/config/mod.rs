//! Persistent application configuration: projects, agent profiles, orchestrator.

pub mod agent_profile;
pub mod catalog;
pub mod defaults;
pub mod learning;
pub mod local_coder;
pub mod local_model;
pub mod migrate;
pub mod migrate_agents;
pub mod migrate_agents_v3;
pub mod model;
pub mod model_names;
pub mod providers;
pub mod skill_rules;
pub mod store;
pub mod ui;
pub mod validate;
pub mod validate_agents;

#[cfg(test)]
mod agent_switch_tests;

pub use model::*;
