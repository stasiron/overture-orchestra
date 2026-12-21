//! Persistent application configuration: projects, agent profiles, orchestrator.

pub mod catalog;
pub mod defaults;
pub mod local_coder;
pub mod local_model;
pub mod migrate;
pub mod migrate_agents;
pub mod migrate_agents_v3;
pub mod model;
pub mod providers;
pub mod store;
pub mod ui;
pub mod validate;

pub use model::*;
