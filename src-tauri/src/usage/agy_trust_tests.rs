use super::*;
use crate::config::defaults::default_config;
use crate::config::Project;

const STATUS: &str =
    r#"{"statusLine":{"type":"command","command":"C:/2o/2o.exe --statusline C:/d/status"}}"#;

#[test]
fn session_json_keeps_the_status_line_and_trusts_the_folder() {
    let json = session_settings_json(STATUS, Path::new(r"C:\wt\p1\polish\step-2"));
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        v["statusLine"]["command"],
        "C:/2o/2o.exe --statusline C:/d/status"
    );
    assert_eq!(v["trustedWorkspaces"], json!([r"C:\wt\p1\polish\step-2"]));
}

#[cfg(windows)]
#[test]
fn trusted_folder_uses_backslashes_like_agy() {
    let json = session_settings_json(STATUS, Path::new("C:/wt/p1/step-2"));
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["trustedWorkspaces"], json!([r"C:\wt\p1\step-2"]));
}

#[test]
fn broken_status_json_still_gives_the_trusted_folder() {
    let v: Value = serde_json::from_str(&session_settings_json("nope", Path::new("x"))).unwrap();
    assert_eq!(v["trustedWorkspaces"], json!(["x"]));
    assert!(v.get("statusLine").is_none());
}

#[test]
fn inside_ignores_case_and_slashes_but_not_the_root_itself() {
    let root = Path::new(r"C:\Data\worktrees\p1");
    assert!(is_inside(
        Path::new("c:/data/worktrees/p1/polish/step-2"),
        root
    ));
    assert!(!is_inside(root, root));
    assert!(!is_inside(Path::new(r"C:\Data\worktrees\p10\x"), root));
    assert!(!is_inside(Path::new(r"C:\Projects\app"), root));
    assert!(!is_inside(Path::new(r"C:\x"), Path::new("")));
}

#[test]
fn only_trusted_agy_sessions_in_worktrees_apply() {
    let root = Path::new(r"C:\wt\p1");
    let wt = Path::new(r"C:\wt\p1\polish\step-2");
    let agy = Some(&Provider::Antigravity);
    assert!(applies(agy, Some(true), wt, root));
    assert!(!applies(agy, Some(false), wt, root));
    assert!(!applies(agy, None, wt, root));
    assert!(!applies(
        agy,
        Some(true),
        Path::new(r"C:\Projects\app"),
        root
    ));
    assert!(!applies(Some(&Provider::Claude), Some(true), wt, root));
    assert!(!applies(None, Some(true), wt, root));
}

#[test]
fn worktree_root_prefers_the_configured_one() {
    let data = Path::new("C:/data");
    assert_eq!(worktree_root(None, data), data.join("worktrees"));
    assert_eq!(worktree_root(Some("D:/wt"), data), PathBuf::from("D:/wt"));
}

#[test]
fn prune_keeps_only_live_sessions() {
    let dir = tempfile::tempdir().unwrap();
    let live = write_session_settings(dir.path(), "live", "{}").unwrap();
    let gone = write_session_settings(dir.path(), "gone", "{}").unwrap();
    let other = dir.path().join("notes.txt");
    std::fs::write(&other, "x").unwrap();
    prune(dir.path(), &["live".into()]);
    assert!(live.is_file());
    assert!(!gone.exists());
    assert!(other.is_file());
    prune(&dir.path().join("missing"), &[]);
}

/// A data folder with the shared agy settings and a project `p1` with `trust`.
pub(crate) fn setup(trust: Option<bool>) -> (tempfile::TempDir, AppConfig, UsagePaths) {
    let dir = tempfile::tempdir().unwrap();
    let agy = dir.path().join("agy-settings.json");
    std::fs::write(&agy, STATUS).unwrap();
    let mut cfg = default_config();
    cfg.projects.push(Project {
        id: "p1".into(),
        name: "App".into(),
        path: "C:/Projects/app".into(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: trust,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    let usage = UsagePaths {
        settings: None,
        agy_settings: Some(agy),
        dir: dir.path().join("status"),
    };
    (dir, cfg, usage)
}

#[test]
fn trusted_worktree_session_gets_its_own_file() {
    let (dir, cfg, usage) = setup(Some(true));
    let wt = dir
        .path()
        .join("worktrees")
        .join("p1")
        .join("polish")
        .join("step-2");
    let agy = Some(&Provider::Antigravity);
    let (id, path) = session_file(&cfg, agy, "p1", &wt, &usage).unwrap();
    assert_eq!(path, dir.path().join(DIR).join(format!("{id}.json")));
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(v["trustedWorkspaces"], json!([folder(&wt)]));
    assert!(v["statusLine"]["command"].is_string());
}

#[test]
fn other_sessions_keep_the_shared_file() {
    let (dir, cfg, usage) = setup(Some(true));
    let wt = dir.path().join("worktrees").join("p1").join("step-2");
    let agy = Some(&Provider::Antigravity);
    let project = Path::new("C:/Projects/app");
    assert!(session_file(&cfg, agy, "p1", project, &usage).is_none());
    assert!(session_file(&cfg, agy, "nope", &wt, &usage).is_none());
    assert!(session_file(&cfg, Some(&Provider::Claude), "p1", &wt, &usage).is_none());
    let (dir, cfg, usage) = setup(None);
    let wt = dir.path().join("worktrees").join("p1").join("step-2");
    assert!(session_file(&cfg, agy, "p1", &wt, &usage).is_none());
    assert!(!dir.path().join(DIR).exists());
}
