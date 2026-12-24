//! Educational mode: the downloaded pack and the person's progress, both in
//! `<app_local_data_dir>/learning/`.

mod pack;
#[cfg(test)]
mod pack_tests;
mod pack_types;
mod pack_wizard;
mod progress;
#[cfg(test)]
mod progress_tests;

use std::path::Path;

use serde::Serialize;

pub use pack::{load_pack, PackError};
pub use pack_types::LearningPack;
pub use progress::{read, record, reset, set_known, LogEntry, Progress, ProgressError};

pub const DIR: &str = "learning";
pub const PACK_FILE: &str = "learning-pack.json";
pub const PROGRESS_FILE: &str = "progress.json";

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LearningStatus {
    pub pack: Option<LearningPack>,
    pub error: Option<String>,
    pub path: String,
    pub url: String,
    pub app_version: String,
}

/// `dir` = the learning folder.
pub fn status(dir: &Path) -> LearningStatus {
    let path = dir.join(PACK_FILE);
    let (pack, error) = match load_pack(&path) {
        Ok(Some((pack, warning))) => (Some(pack), warning),
        Ok(None) => (None, None),
        Err(e) => (None, Some(e.to_string())),
    };
    let version = env!("CARGO_PKG_VERSION");
    LearningStatus {
        pack,
        error,
        path: path.to_string_lossy().into_owned(),
        url: format!(
            "https://github.com/stasiron/overture-orchestra/releases/download/v{version}/{PACK_FILE}"
        ),
        app_version: version.into(),
    }
}
