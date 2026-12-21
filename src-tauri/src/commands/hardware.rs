//! Graphics cards and RAM of this computer, for the Local model settings.

use crate::hardware::{detect, Hardware};

/// Runs `nvidia-smi` / `reg`, so it is async (off the UI thread).
#[tauri::command(async)]
pub fn hardware_info() -> Hardware {
    detect()
}
