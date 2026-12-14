use overture_orchestra_lib::config::store;
use overture_orchestra_lib::state::{check_project, AppState};

fn setup() -> (tempfile::TempDir, AppState, String) {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("Moje Repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let state = AppState::load(dir.path().join("cfg").join("config.json"));
    (dir, state, repo.to_string_lossy().to_string())
}

#[test]
fn check_project_detects_folder_and_git() {
    let (dir, _, repo) = setup();
    let plain = dir.path().join("plain");
    std::fs::create_dir(&plain).unwrap();
    let c = check_project(&repo);
    assert!(c.exists && c.is_git_repo);
    let c = check_project(&plain.to_string_lossy());
    assert!(c.exists && !c.is_git_repo);
    assert!(!check_project(&dir.path().join("nope").to_string_lossy()).exists);
}

#[test]
fn add_project_persists_with_name_and_color() {
    let (dir, state, repo) = setup();
    let p = state.add_project(&repo).unwrap();
    assert_eq!(p.name, "Moje Repo");
    assert_eq!(p.color, "#E4572E");
    assert_eq!(p.id.len(), 36);
    let (on_disk, _) = store::load(&dir.path().join("cfg").join("config.json"));
    assert_eq!(on_disk.projects, vec![p]);
}

#[test]
fn second_project_gets_another_color_and_duplicates_are_rejected() {
    let (dir, state, repo) = setup();
    let other = dir.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let a = state.add_project(&repo).unwrap();
    let b = state.add_project(&other.to_string_lossy()).unwrap();
    assert_ne!(a.color, b.color);
    let dup = format!("{}\\", repo.to_uppercase());
    assert!(state
        .add_project(&dup)
        .unwrap_err()
        .contains("already added"));
    assert!(state
        .add_project(&dir.path().join("x").to_string_lossy())
        .is_err());
}

#[test]
fn update_and_remove_project() {
    let (_dir, state, repo) = setup();
    let mut p = state.add_project(&repo).unwrap();
    p.color = "#000000".into();
    p.name = "Renamed".into();
    state.update_project(p.clone()).unwrap();
    assert_eq!(state.snapshot().unwrap().projects[0], p);
    p.color = "black".into();
    assert!(state
        .update_project(p.clone())
        .unwrap_err()
        .contains("invalid color"));
    state.remove_project(&p.id).unwrap();
    assert!(state.snapshot().unwrap().projects.is_empty());
    assert!(state.remove_project(&p.id).is_err());
    assert!(std::path::Path::new(&repo).exists());
}

#[test]
fn save_config_rejects_invalid_and_keeps_old_state() {
    let (_dir, state, _) = setup();
    let mut cfg = state.snapshot().unwrap();
    cfg.parallel_limits.claude = 0;
    assert!(state.save_config(cfg).is_err());
    assert_eq!(state.snapshot().unwrap().parallel_limits.claude, 3);
}
