use std::collections::HashMap;

use super::processes::{
    collect_own_pids, own_cpu_pct, own_ram_mb, system_cpu_pct, ProcInfo, SystemTimes,
};
use super::{Monitor, OwnUsage, UsageSample};

const MIB: u64 = 1024 * 1024;

fn proc(pid: u32, ppid: u32, exe: &str, ct: u64, cpu: u64, ram_mb: u64) -> ProcInfo {
    ProcInfo {
        pid,
        parent_pid: ppid,
        exe_name: exe.into(),
        creation_time: Some(ct),
        cpu_time: Some(cpu),
        ram_bytes: ram_mb * MIB,
    }
}

#[test]
fn process_tree_includes_ollama_guards_pid_reuse_and_dedups() {
    let procs = vec![
        proc(10, 1, "overture-orchestra.exe", 100, 0, 50),
        proc(20, 10, "claude.exe", 200, 0, 30),
        proc(30, 20, "node.exe", 300, 0, 20),
        proc(40, 10, "reused-parent.exe", 50, 0, 99),
        proc(41, 40, "child-of-reused.exe", 150, 0, 99),
        proc(50, 10, "Ollama.exe", 250, 0, 40),
        proc(60, 50, "ollama_runner.exe", 260, 0, 60),
        proc(70, 999, "Ollama App.exe", 10, 0, 15),
        proc(71, 70, "helper.exe", 15, 0, 5),
        proc(80, 999, "chrome.exe", 200, 0, 500),
    ];
    let own = collect_own_pids(&procs, 10);
    assert_eq!(own, [10, 20, 30, 50, 60, 70, 71].into_iter().collect());
    let refs: Vec<&ProcInfo> = procs.iter().filter(|p| own.contains(&p.pid)).collect();
    assert_eq!(own_ram_mb(&refs), 220);

    let mut with_unknown_root = vec![ProcInfo {
        pid: 5,
        parent_pid: 1,
        exe_name: "ollama.exe".into(),
        creation_time: None,
        cpu_time: None,
        ram_bytes: 0,
    }];
    with_unknown_root.extend(procs);
    assert!(collect_own_pids(&with_unknown_root, 10).contains(&30));
}

#[test]
fn cpu_deltas_scale_by_logical_cores_and_ignore_stale_procs() {
    let prev_sys = SystemTimes {
        idle: 100,
        kernel: 200,
        user: 100,
    };
    let curr_sys = SystemTimes {
        idle: 160,
        kernel: 300,
        user: 200,
    };
    assert_eq!(system_cpu_pct(prev_sys, curr_sys), Some(70.0));
    assert_eq!(system_cpu_pct(curr_sys, curr_sys), None);

    let prev_procs = HashMap::from([((10, 100), 1000)]);
    let p_existing = proc(10, 1, "2o.exe", 100, 1400, 10);
    let p_new = proc(20, 10, "agent.exe", 550, 200, 10);
    let p_stale = proc(30, 10, "old.exe", 400, 9000, 10);
    let curr = vec![&p_existing, &p_new, &p_stale, &p_existing];
    let pct = own_cpu_pct(&prev_procs, 500, &curr, 1000, 4).unwrap();
    assert!((pct - 15.0).abs() < 1e-9);
}

#[test]
fn serializes_like_ts_contract() {
    let sample = UsageSample {
        ts_ms: 1234,
        cpu_pct: Some(12.5),
        ram_used_mb: Some(8000),
        ram_total_mb: Some(32000),
        vram_total_mb: Some(8192),
        own: OwnUsage {
            cpu_pct: Some(1.5),
            ram_mb: Some(250),
            ..Default::default()
        },
        ..Default::default()
    };
    let v = serde_json::to_value(&sample).unwrap();
    assert_eq!(v["tsMs"], 1234);
    assert_eq!(v["ramUsedMb"], 8000);
    assert_eq!(v["ramTotalMb"], 32000);
    assert_eq!(v["vramTotalMb"], 8192);
    assert_eq!(v["own"]["cpuPct"], 1.5);
    assert_eq!(v["own"]["ramMb"], 250);
    assert!(v["gpuPct"].is_null());
}

#[cfg(windows)]
#[test]
fn live_windows_two_samples_within_ranges() {
    let monitor = Monitor::new();
    let s1 = monitor.sample();
    assert!(s1.ts_ms > 0 && s1.cpu_pct.is_none() && s1.own.cpu_pct.is_none());
    assert!(s1.ram_total_mb.is_some_and(|t| t > 0) && s1.ram_used_mb <= s1.ram_total_mb);
    assert!(s1.own.ram_mb.is_some_and(|r| r > 0));

    std::thread::sleep(std::time::Duration::from_millis(300));
    let s2 = monitor.sample();

    assert!(s2.ts_ms >= s1.ts_ms);
    assert!(s2.cpu_pct.is_some_and(|v| (0.0..=100.0).contains(&v)));
    assert!(s2.own.cpu_pct.is_some_and(|v| (0.0..=100.0).contains(&v)));
    assert!(s2.gpu_pct.is_none_or(|v| (0.0..=100.0).contains(&v)));
    assert!(s2.own.gpu_pct.is_none_or(|v| (0.0..=100.0).contains(&v)));
}
