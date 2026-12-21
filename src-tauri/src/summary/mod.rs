//! Short branch summaries from a small local model (Ollama). Input comes from git and the plan step only;
//! the result is shown to the human in the UI and never sent to an agent or the network.

pub mod input;
#[cfg(test)]
mod input_tests;
pub mod ollama;
