//! Conflicts between two task branches with the same base: each merges cleanly on its own,
//! but whichever is merged second would conflict.

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;

use super::conflicts::{merge_conflicts, ConflictState};
use super::run::run_git;
use super::snapshot_types::BranchInfo;

pub const MAX_PAIRS: usize = 40;

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SiblingConflict {
    pub branch: String,
    pub files: Vec<String>,
}

/// "a@head|b@head" → conflicting files (empty = clean together); "own:…" → files a branch changed.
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

/// Files a branch changed since it left its base (`base...branch`).
fn own_files(
    dir: &Path,
    b: &BranchInfo,
    base_head: &str,
    cache: &PairCache,
    kept: &mut PairCache,
) -> Vec<String> {
    let base = b.base.as_deref().unwrap_or_default();
    let key = format!("own:{}@{}|{base}@{base_head}", b.name, b.head);
    let files = cache.get(&key).cloned().unwrap_or_else(|| {
        run_git(
            dir,
            &["diff", "--name-only", &format!("{base}...{}", b.name)],
        )
        .map(|out| out.lines().map(String::from).collect())
        .unwrap_or_default()
    });
    kept.insert(key, files.clone());
    files
}

/// Fills `conflicts_with` on both branches of each conflicting pair; returns the cache to keep.
/// Only files both branches changed count: a branch that is behind its base conflicts with every
/// sibling that has the base's newer commits, and that is its conflict with the base, not with them.
pub fn add_sibling_conflicts(
    dir: &Path,
    branches: &mut [BranchInfo],
    old: &PairCache,
) -> PairCache {
    let mut kept = PairCache::new();
    let heads: HashMap<String, String> = branches
        .iter()
        .map(|b| (b.name.clone(), b.head.clone()))
        .collect();
    let own = |b: &BranchInfo, kept: &mut PairCache| {
        let base_head = b
            .base
            .as_ref()
            .and_then(|x| heads.get(x))
            .cloned()
            .unwrap_or_default();
        own_files(dir, b, &base_head, old, kept)
    };
    for (i, j) in sibling_pairs(branches) {
        let (a, b) = (&branches[i], &branches[j]);
        let (fa, fb) = (own(a, &mut kept), own(b, &mut kept));
        let shared: Vec<&String> = fa.iter().filter(|f| fb.contains(f)).collect();
        if shared.is_empty() {
            continue;
        }
        let key = format!("{}@{}|{}@{}", a.name, a.head, b.name, b.head);
        let files: Vec<String> = old
            .get(&key)
            .cloned()
            .unwrap_or_else(|| match merge_conflicts(dir, &a.name, &b.name) {
                ConflictState::Conflicts { files } => files,
                _ => Vec::new(),
            })
            .into_iter()
            .filter(|f| shared.contains(&f))
            .collect();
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
