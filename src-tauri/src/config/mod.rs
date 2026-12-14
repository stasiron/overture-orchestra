//! Persistent application configuration: projects, agent profiles, orchestrator.

pub mod defaults;
pub mod model;
pub mod store;
pub mod validate;

pub use model::*;
