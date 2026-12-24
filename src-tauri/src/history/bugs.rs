//! Bugs per plan step, from `.tasks/bugs.csv` of each plan repository (the orchestrator
//! writes it: `date,plan,step,author,fixer,found_by,bug`). Read only; no file = no bugs.

use std::collections::HashMap;
use std::path::Path;

use crate::config::Project;
use crate::plan::repos::{plan_repos, repo_dir};

/// (project id, plan id, step) → number of bugs.
pub type Bugs = HashMap<(String, String, u32), u32>;

/// Only `plan` and `step` are needed; they come before the quoted `bug` field and its commas.
fn add(bugs: &mut Bugs, project_id: &str, repo: &str, csv: &str) {
    for line in csv.lines() {
        let mut fields = line.split(',').map(|f| f.trim().trim_matches('"'));
        let (Some(plan), Some(step)) = (fields.nth(1), fields.next()) else {
            continue;
        };
        // The header row has no number here.
        let Ok(step) = step.parse() else {
            continue;
        };
        let plan = if repo.is_empty() {
            plan.to_string()
        } else {
            format!("{repo}/{plan}")
        };
        *bugs.entry((project_id.into(), plan, step)).or_default() += 1;
    }
}

pub fn read<'a>(projects: impl IntoIterator<Item = &'a Project>) -> Bugs {
    let mut bugs = Bugs::new();
    for p in projects {
        let root = Path::new(&p.path);
        for repo in plan_repos(root) {
            let file = repo_dir(root, &repo).join(".tasks/bugs.csv");
            if let Ok(csv) = std::fs::read_to_string(file) {
                add(&mut bugs, &p.id, &repo, &csv);
            }
        }
    }
    bugs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_rows_per_step_and_prefixes_the_submodule() {
        let mut bugs = Bugs::new();
        let csv = "\u{feff}date,plan,step,author,fixer,found_by,bug\n\
            2026-01-31,login,3,a,b,human,\"Save, when empty, did nothing\"\n\
            \"2026-02-01\",\"login\",\"3\",\"a\",\"b\",\"agent\",\"x\"\n\
            broken line\n";
        add(&mut bugs, "p", "", csv);
        add(&mut bugs, "p", "games", csv);
        assert_eq!(bugs[&("p".into(), "login".into(), 3)], 2);
        assert_eq!(bugs[&("p".into(), "games/login".into(), 3)], 2);
        assert_eq!(bugs.len(), 2);
    }
}
