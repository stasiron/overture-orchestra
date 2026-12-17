//! Conventional Commits subjects: `type(scope)!: text`.

use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CommitInfo {
    pub hash: String,
    pub short: String,
    pub subject: String,
    pub author: String,
    pub time_ms: u64,
    /// feat, fix, docs… (None when the subject has no type).
    pub kind: Option<String>,
    pub scope: Option<String>,
    pub breaking: bool,
}

/// "feat(api)!: x" → (feat, api, true). A subject without `type:` gives (None, None, false),
/// except that "BREAKING CHANGE" anywhere marks it breaking.
pub fn parse_conventional(subject: &str) -> (Option<String>, Option<String>, bool) {
    let marked = subject.contains("BREAKING CHANGE") || subject.contains("BREAKING-CHANGE");
    let Some((head, _)) = subject.split_once(':') else {
        return (None, None, marked);
    };
    let (head, bang) = match head.strip_suffix('!') {
        Some(h) => (h, true),
        None => (head, false),
    };
    let (kind, scope) = match head.split_once('(') {
        Some((k, rest)) => match rest.strip_suffix(')') {
            Some(scope) if !scope.is_empty() && !scope.contains(['(', ')']) => (k, Some(scope)),
            _ => return (None, None, marked),
        },
        None => (head, None),
    };
    let word = !kind.is_empty() && kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !word {
        return (None, None, marked);
    }
    (
        Some(kind.to_ascii_lowercase()),
        scope.map(str::to_string),
        bang || marked,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> (Option<&str>, Option<&str>, bool) {
        let (k, sc, b) = parse_conventional(s);
        // Leaking is fine in tests: it keeps the expected values short.
        let leak = |x: Option<String>| x.map(|v| &*v.leak());
        (leak(k), leak(sc), b)
    }

    #[test]
    fn types_scopes_and_breaking() {
        assert_eq!(
            p("feat(api)!: new login"),
            (Some("feat"), Some("api"), true)
        );
        assert_eq!(p("fix: typo"), (Some("fix"), None, false));
        assert_eq!(p("Feat(ui): x"), (Some("feat"), Some("ui"), false));
        assert_eq!(p("refactor!: drop v1"), (Some("refactor"), None, true));
        assert_eq!(
            p("feat(2o-git-tree): step 1 - x"),
            (Some("feat"), Some("2o-git-tree"), false)
        );
    }

    #[test]
    fn breaking_change_in_the_subject() {
        assert_eq!(
            p("chore: BREAKING CHANGE config v2"),
            (Some("chore"), None, true)
        );
        assert_eq!(p("Update deps BREAKING CHANGE"), (None, None, true));
    }

    #[test]
    fn subjects_without_a_type() {
        assert_eq!(p("Merge branch 'main' into feat/a"), (None, None, false));
        assert_eq!(p("Fix the thing: really"), (None, None, false));
        assert_eq!(p("feat(: broken"), (None, None, false));
        assert_eq!(p(": empty"), (None, None, false));
    }
}
