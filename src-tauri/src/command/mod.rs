//! Turns an agent profile into the program, arguments and folder that start it.

pub mod build;
pub mod resolve;
pub mod sanitize;

pub use build::{build, build_with, CommandError, CommandSpec, Vars};
pub use sanitize::sanitize_prompt;
