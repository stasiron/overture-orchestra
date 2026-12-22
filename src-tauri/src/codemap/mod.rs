//! The code map: the Understand-Anything graph of a project and its read-only viewer.
//! 2O only reads the graph; an agent builds it (`/understand`).

use serde::Serialize;

pub mod status;
pub mod viewer;

pub use status::map_status;
pub use viewer::prepare_viewer;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapStatus {
    pub exists: bool,
    pub analyzed_at: Option<String>,
    pub commit: Option<String>,
    /// None = unknown (no commit in the graph, or git does not know it).
    pub commits_behind: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapViewer {
    /// One PowerShell line that serves the graph until its terminal is closed.
    pub command: String,
    pub url: String,
}
