//! Manual check definitions in a plan file and in the loaded [`super::model::Plan`].

use serde::{Deserialize, Serialize};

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
