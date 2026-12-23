//! Live CPU, RAM, GPU and VRAM usage for the whole computer and for 2O + Ollama.

use tauri::State;

use crate::monitor::{Monitor, UsageSample};

/// Reads Windows counters and process stats off the UI thread.
#[tauri::command(async)]
pub fn usage_sample(monitor: State<'_, Monitor>) -> UsageSample {
    monitor.sample()
}
