use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What the orchestrator writes: `.tasks/<slug>.plan.json` (format version 1).
/// Unknown fields are errors, so a typo never disappears silently.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlanFile {
    pub version: u32,
    pub title: String,
    #[serde(default = "draft")]
    pub status: String,
    #[serde(default)]
    pub target_branch: Option<String>,
    #[serde(default)]
    pub goal: String,
    pub steps: Vec<StepFile>,
    #[serde(default)]
    pub notes: String,
    /// Manual tests for the human, ticked in the Checks tab.
    #[serde(default)]
    pub checks: Vec<CheckFile>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CheckFile {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub expect: String,
    #[serde(default)]
    pub group: String,
}

/// A manual check as the Checks tab shows it (same fields as [`CheckFile`]).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanCheck {
    pub id: String,
    pub text: String,
    pub expect: String,
    pub group: String,
}

impl From<CheckFile> for PlanCheck {
    fn from(c: CheckFile) -> Self {
        PlanCheck {
            id: c.id,
            text: c.text,
            expect: c.expect,
            group: c.group,
        }
    }
}

fn draft() -> String {
    "draft".into()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StepFile {
    pub id: u32,
    pub title: String,
    pub task: String,
    pub agent: String,
    #[serde(default)]
    pub effort: Option<String>,
    pub depends_on: Vec<u32>,
    pub files: Vec<String>,
    #[serde(default)]
    pub verify: Option<String>,
    /// Skills of the agent's program the step should use (names from the orchestrator's list).
    #[serde(default)]
    pub skills: Vec<String>,
    /// Levels of always-on plugins: the plugin without `@<marketplace>` → level.
    #[serde(default)]
    pub modes: BTreeMap<String, String>,
    #[serde(default)]
    pub done: bool,
}

/// A plan as the board shows it; `errors` block starting its steps.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// Unique in the project: "<slug>" or "<repo>/<slug>".
    pub id: String,
    pub slug: String,
    /// "" = the project folder, else the submodule path, e.g. "party-games".
    pub repo: String,
    /// Path relative to the project, e.g. "party-games/.tasks/login.plan.json".
    pub file: String,
    pub title: String,
    pub status: String,
    pub target_branch: Option<String>,
    pub goal: String,
    pub notes: String,
    pub steps: Vec<PlanStep>,
    pub checks: Vec<PlanCheck>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub modified_ms: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanStep {
    pub id: u32,
    pub title: String,
    pub task: String,
    pub agent_id: String,
    pub effort: Option<String>,
    pub depends_on: Vec<u32>,
    pub files: Vec<String>,
    pub verify: Option<String>,
    pub skills: Vec<String>,
    pub modes: BTreeMap<String, String>,
    pub done: bool,
    /// Done in the plan copy inside this step's worktree (waiting to be merged).
    pub done_in_branch: bool,
}

impl From<StepFile> for PlanStep {
    fn from(s: StepFile) -> Self {
        PlanStep {
            id: s.id,
            title: s.title,
            task: s.task,
            agent_id: s.agent,
            effort: s.effort,
            depends_on: s.depends_on,
            files: s.files,
            verify: s.verify,
            skills: s.skills,
            modes: s.modes,
            done: s.done,
            done_in_branch: false,
        }
    }
}

impl Plan {
    pub fn step(&self, id: u32) -> Option<&PlanStep> {
        self.steps.iter().find(|s| s.id == id)
    }
}
