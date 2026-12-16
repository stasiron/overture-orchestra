//! The dependency graph of a plan's steps.

use std::collections::{HashMap, HashSet};

use super::model::Plan;

fn deps(plan: &Plan) -> HashMap<u32, Vec<u32>> {
    plan.steps
        .iter()
        .map(|s| {
            (
                s.id,
                s.depends_on
                    .iter()
                    .copied()
                    .filter(|d| *d != s.id)
                    .collect(),
            )
        })
        .collect()
}

fn cycle_from(
    n: u32,
    deps: &HashMap<u32, Vec<u32>>,
    done: &mut HashSet<u32>,
    path: &mut Vec<u32>,
) -> bool {
    if path.contains(&n) {
        return true;
    }
    if !done.insert(n) {
        return false;
    }
    path.push(n);
    let found = deps
        .get(&n)
        .is_some_and(|ds| ds.iter().any(|d| cycle_from(*d, deps, done, path)));
    path.pop();
    found
}

/// True when steps wait for each other in a circle (a step waiting for itself is reported apart).
pub fn has_cycle(plan: &Plan) -> bool {
    let deps = deps(plan);
    let mut done = HashSet::new();
    let mut ids: Vec<u32> = deps.keys().copied().collect();
    ids.sort_unstable();
    ids.iter()
        .any(|n| cycle_from(*n, &deps, &mut done, &mut Vec::new()))
}

fn collect(
    n: u32,
    deps: &HashMap<u32, Vec<u32>>,
    memo: &mut HashMap<u32, HashSet<u32>>,
    visiting: &mut HashSet<u32>,
) -> HashSet<u32> {
    if let Some(a) = memo.get(&n) {
        return a.clone();
    }
    let mut out = HashSet::new();
    if visiting.insert(n) {
        for d in deps.get(&n).into_iter().flatten() {
            out.insert(*d);
            out.extend(collect(*d, deps, memo, visiting));
        }
        visiting.remove(&n);
    }
    memo.insert(n, out.clone());
    out
}

/// Every step's direct and indirect dependencies.
pub fn ancestors(plan: &Plan) -> HashMap<u32, HashSet<u32>> {
    let deps = deps(plan);
    let mut memo = HashMap::new();
    for id in deps.keys() {
        collect(*id, &deps, &mut memo, &mut HashSet::new());
    }
    memo
}
