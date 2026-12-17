//! What the Deployments tab shows.

use serde::Serialize;

use crate::git::github_status::GitHubStatus;

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DeploySource {
    #[default]
    GitHub,
    Release,
    Tag,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Deployment {
    pub source: DeploySource,
    /// GitHub deployment id (0 for releases and tags).
    pub id: u64,
    /// Environment name; "" for releases and tags.
    pub environment: String,
    pub production: bool,
    pub git_ref: Option<String>,
    pub sha: Option<String>,
    /// success | failure | pending | inactive | unknown
    pub state: String,
    pub url: Option<String>,
    pub created_ms: u64,
    pub description: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentView {
    pub name: String,
    pub production: bool,
    pub latest: Deployment,
    /// Newest first, the latest included.
    pub history: Vec<Deployment>,
    /// Local branches that contain the deployed commit; None when the commit is not in the local repository.
    pub branches_containing: Option<Vec<String>>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MatrixCell {
    pub env: String,
    /// The branch's head is in the environment's deployed commit; None = that commit is not local.
    pub contains: Option<bool>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MatrixRow {
    pub branch: String,
    pub cells: Vec<MatrixCell>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NoteExcerpt {
    pub plan_id: String,
    pub plan_title: String,
    pub line: String,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeployOverview {
    pub repo: String,
    pub github: GitHubStatus,
    pub environments: Vec<EnvironmentView>,
    pub releases: Vec<Deployment>,
    pub tags: Vec<Deployment>,
    pub matrix: Vec<MatrixRow>,
    pub notes: Vec<NoteExcerpt>,
    pub warnings: Vec<String>,
    pub taken_at_ms: u64,
}
