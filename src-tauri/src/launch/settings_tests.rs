use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::*;
use crate::command::ConversationMode;
use crate::launch::{manual_meta, start_in_folder, FolderStart};
use crate::pty::{OutputSink, SessionManager};
use crate::usage::agy_trust::tests::setup;

struct NoSink;
impl OutputSink for NoSink {
    fn output(&self, _: &str, _: &str) {}
    fn status(&self, _: &SessionInfo) {}
}

fn session(cfg: &AppConfig, agent: &str, cwd: &Path) -> (CommandSpec, SessionInfo) {
    let a = cfg.agents.iter().find(|a| a.id == agent).unwrap();
    let p = cfg.projects.iter().find(|p| p.id == "p1").unwrap();
    let meta = manual_meta(p, Some(a));
    let spec = CommandSpec {
        program: "agy".into(),
        args: vec![],
        cwd: cwd.to_path_buf(),
    };
    (spec, meta)
}

fn settings_arg(spec: &CommandSpec) -> PathBuf {
    assert_eq!(spec.args[spec.args.len() - 2], "--settings");
    PathBuf::from(spec.args.last().unwrap())
}

#[test]
fn trusted_agy_worktree_session_gets_its_own_file_and_id() {
    let (dir, cfg, usage) = setup(Some(true));
    let wt = dir.path().join("worktrees/p1/polish/step-2");
    let (mut spec, mut meta) = session(&cfg, "gemini-neon", &wt);
    add_agent_settings(&cfg, &mut spec, &mut meta, &usage);
    let file = settings_arg(&spec);
    assert_eq!(
        file,
        dir.path()
            .join(agy_trust::DIR)
            .join(format!("{}.json", meta.id))
    );
    assert!(file.is_file());
}

#[test]
fn untrusted_project_folder_and_claude_keep_the_shared_settings() {
    let (dir, cfg, usage) = setup(Some(false));
    let wt = dir.path().join("worktrees").join("p1").join("step-2");
    let (mut spec, mut meta) = session(&cfg, "gemini-neon", &wt);
    add_agent_settings(&cfg, &mut spec, &mut meta, &usage);
    assert_eq!(&settings_arg(&spec), usage.agy_settings.as_ref().unwrap());
    assert!(meta.id.is_empty());

    let (dir, cfg, mut usage) = setup(Some(true));
    let (mut spec, mut meta) = session(&cfg, "gemini-neon", Path::new("C:/Projects/app"));
    add_agent_settings(&cfg, &mut spec, &mut meta, &usage);
    assert_eq!(&settings_arg(&spec), usage.agy_settings.as_ref().unwrap());

    usage.settings = Some(dir.path().join("claude-settings.json"));
    let wt = dir.path().join("worktrees").join("p1").join("step-2");
    let (mut spec, mut meta) = session(&cfg, "claude-sonnet", &wt);
    add_agent_settings(&cfg, &mut spec, &mut meta, &usage);
    assert_eq!(&settings_arg(&spec), usage.settings.as_ref().unwrap());
    assert!(meta.id.is_empty());
}

#[test]
fn started_session_keeps_the_id_of_its_settings_file() {
    let (dir, mut cfg, usage) = setup(Some(true));
    cfg.agents.iter_mut().for_each(|a| a.command = "cmd".into());
    cfg.projects
        .iter_mut()
        .for_each(|p| p.path = dir.path().to_string_lossy().to_string());
    let wt = dir.path().join("worktrees").join("p1").join("step-2");
    std::fs::create_dir_all(&wt).unwrap();
    let m = SessionManager::new(Arc::new(NoSink));
    let start = FolderStart {
        project_id: "p1",
        agent_id: Some("gemini-neon"),
        cwd: &wt,
        branch: Some("2o/polish/step-2"),
        title: "Step 2".into(),
        conversation: ConversationMode::New,
        keep_id: None,
        effort: None,
        skills: Default::default(),
        cols: 80,
        rows: 24,
    };
    let info = start_in_folder(&cfg, &m, &usage, start).unwrap();
    m.kill_all();
    assert!(dir
        .path()
        .join(agy_trust::DIR)
        .join(format!("{}.json", info.id))
        .is_file());
}

#[test]
fn claude_per_session_settings_and_external_and_prune() {
    let (dir, cfg, mut usage) = setup(None);
    let d = dir.path();
    let shared = d.join("claude-settings.json");
    let base =
        crate::usage::cli::settings_json(Path::new("C:/2o.exe"), &d.join("status"), &d.join("sig"));
    std::fs::write(&shared, &base).unwrap();
    usage.settings = Some(shared);
    let (mut spec, mut meta) = session(&cfg, "claude-sonnet", d);
    meta.skills = serde_json::from_str(
        r#"{"states":{"ua@x":"off","teach":"off"},"modes":{"ponytail@ponytail":"ultra"}}"#,
    )
    .unwrap();
    add_agent_settings(&cfg, &mut spec, &mut meta, &usage);
    let file = settings_arg(&spec);
    assert_eq!(
        file,
        d.join(CLAUDE_SETTINGS_DIR)
            .join(format!("{}.json", meta.id))
    );
    let read =
        |p: &Path| serde_json::from_str::<Value>(&std::fs::read_to_string(p).unwrap()).unwrap();
    let v = read(&file);
    assert!(v.get("statusLine").is_some() && v.get("hooks").is_some());
    assert!(v["enabledPlugins"]["ua@x"] == false && v["skillOverrides"]["teach"] == "off");
    assert_eq!(v["env"]["PONYTAIL_DEFAULT_MODE"], "ultra");

    let (mut ext, _) = session(&cfg, "claude-sonnet", d);
    add_external_settings(&mut ext, &meta, &usage);
    let ext_file = settings_arg(&ext);
    let ev = read(&ext_file);
    assert!(
        ev.get("statusLine").is_none()
            && ev.get("hooks").is_none()
            && ev["enabledPlugins"]["ua@x"] == false
    );
    let (mut empty_ext, empty_meta) = session(&cfg, "claude-sonnet", d);
    add_external_settings(&mut empty_ext, &empty_meta, &usage);
    assert!(empty_ext.args.is_empty());

    let (cdir, now) = (d.join(CLAUDE_SETTINGS_DIR), crate::pty::now_ms());
    crate::usage::cli::prune_claude_settings(&cdir, now + 1000);
    assert!(file.is_file() && ext_file.is_file());
    crate::usage::cli::prune_claude_settings(&cdir, now + crate::usage::store::KEEP_MS + 10_000);
    assert!(!file.exists() && !ext_file.exists());
}
