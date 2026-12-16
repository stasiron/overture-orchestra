use serde::{Deserialize, Serialize};

/// One `.tasks/TODO-<slug>.md` file of a project.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub slug: String,
    /// Path relative to the project, e.g. ".tasks/TODO-login.md".
    pub file: String,
    pub title: String,
    pub status: String,
    pub target_branch: Option<String>,
    pub steps: Vec<PlanStep>,
    pub handoff: Option<String>,
    pub warnings: Vec<String>,
    pub modified_ms: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanStep {
    pub number: u32,
    pub title: String,
    pub done: bool,
    /// Ticked in the plan copy inside this step's worktree (waiting to be merged).
    pub done_in_branch: bool,
    pub agent_id: Option<String>,
    pub depends_on: Vec<u32>,
    pub verify: Option<String>,
    /// Paths written in backticks on the step line.
    pub files: Vec<String>,
}

impl Plan {
    pub fn step(&self, number: u32) -> Option<&PlanStep> {
        self.steps.iter().find(|s| s.number == number)
    }
}
