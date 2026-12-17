//! Persistent application configuration: projects, agent profiles, orchestrator.

pub mod catalog;
pub mod defaults;
pub mod migrate;
pub mod migrate_agents;
pub mod model;
pub mod providers;
pub mod store;
pub mod validate;

pub use model::*;
