//! Conflicts between two task branches with the same base: each merges cleanly on its own,
//! but whichever is merged second would conflict.

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;

use super::conflicts::{merge_conflicts, ConflictState};
use super::snapshot_types::BranchInfo;

pub const MAX_PAIRS: usize = 40;

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SiblingConflict {
    pub branch: String,
    pub files: Vec<String>,
}

/// "a@head|b@head" → conflicting files (empty = they merge cleanly together).
pub type PairCache = HashMap<String, Vec<String>>;

/// Index pairs of unmerged branches with own commits and the same base, at most `MAX_PAIRS`.
pub fn sibling_pairs(branches: &[BranchInfo]) -> Vec<(usize, usize)> {
    let open: Vec<usize> = (0..branches.len())
        .filter(|&i| {
            let b = &branches[i];
            b.base.is_some() && b.ahead_base > 0 && !b.merged_into_base
        })
        .collect();
    let mut pairs = Vec::new();
    for (n, &i) in open.iter().enumerate() {
        for &j in &open[n + 1..] {
            if branches[i].base == branches[j].base {
                pairs.push((i, j));
            }
        }
    }
    pairs.truncate(MAX_PAIRS);
    pairs
}

/// Fills `conflicts_with` on both branches of each conflicting pair; returns the cache to keep.
pub fn add_sibling_conflicts(
    dir: &Path,
    branches: &mut [BranchInfo],
    old: &PairCache,
) -> PairCache {
    let mut kept = PairCache::new();
    for (i, j) in sibling_pairs(branches) {
        let (a, b) = (&branches[i], &branches[j]);
        let key = format!("{}@{}|{}@{}", a.name, a.head, b.name, b.head);
        let files = old.get(&key).cloned().unwrap_or_else(|| {
            match merge_conflicts(dir, &a.name, &b.name) {
                ConflictState::Conflicts { files } => files,
                _ => Vec::new(),
            }
        });
        kept.insert(key, files.clone());
        if !files.is_empty() {
            let (an, bn) = (a.name.clone(), b.name.clone());
            branches[i].conflicts_with.push(SiblingConflict {
                branch: bn,
                files: files.clone(),
            });
            branches[j]
                .conflicts_with
                .push(SiblingConflict { branch: an, files });
        }
    }
    kept
}
