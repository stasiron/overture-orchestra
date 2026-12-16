use std::sync::mpsc::Sender;
use std::time::Instant;

use super::*;

struct ChannelSink(Mutex<Sender<String>>);

impl PlanSink for ChannelSink {
    fn plans_changed(&self, project_id: &str) {
        let _ = self.0.lock().unwrap().send(project_id.to_string());
    }
}

#[test]
fn plan_paths() {
    assert!(is_plan_path(Path::new("C:/p/.tasks/a.plan.json")));
    assert!(is_plan_path(Path::new("C:/p/.tasks")));
    assert!(!is_plan_path(Path::new("C:/p/.tasks/TODO-a.md")));
    assert!(!is_plan_path(Path::new("C:/p/a.plan.json")));
    assert!(!is_plan_path(Path::new("C:/p/README.md")));
}

#[test]
fn reports_changed_plans_once_per_burst() {
    let project = tempfile::tempdir().unwrap();
    let tasks = project.path().join(TASKS_DIR);
    std::fs::create_dir_all(&tasks).unwrap();
    let (tx, rx) = channel();
    let w = PlanWatcher::new(Arc::new(ChannelSink(Mutex::new(tx))));
    w.sync("p1", &plan_dirs(project.path(), &[]));
    assert_eq!(w.watched_count(), 2);
    let start = Instant::now();
    std::fs::write(tasks.join("a.plan.json"), "- [ ] **Step 1:** a").unwrap();
    std::fs::write(tasks.join("a.plan.json"), "- [x] **Step 1:** a").unwrap();
    std::fs::write(tasks.join("notes.txt"), "x").unwrap();
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), "p1");
    assert!(start.elapsed() >= DEBOUNCE);
    assert!(
        rx.recv_timeout(Duration::from_millis(800)).is_err(),
        "one event per burst"
    );
    w.sync("p1", &[]);
    assert_eq!(w.watched_count(), 0);
}
