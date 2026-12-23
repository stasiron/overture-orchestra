//! Pure process-tree selection (with PID reuse guard) and CPU/RAM aggregation.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{SystemTime, UNIX_EPOCH};

const MIB: u64 = 1024 * 1024;
const WINDOWS_TO_UNIX_100NS: u64 = 116_444_736_000_000_000;

/// Snapshot of one running process used to build the 2O + Ollama tree and compute CPU/RAM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcInfo {
    pub pid: u32,
    pub parent_pid: u32,
    pub exe_name: String,
    pub creation_time: Option<u64>,
    pub cpu_time: Option<u64>,
    pub ram_bytes: u64,
}

/// System-wide CPU time counters from `GetSystemTimes` in 100-ns ticks (`kernel` includes `idle`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemTimes {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

/// Matches Ollama host processes running outside 2O's own process tree.
pub fn is_ollama_exe(name: &str) -> bool {
    name.eq_ignore_ascii_case("ollama.exe") || name.eq_ignore_ascii_case("ollama app.exe")
}

/// All PIDs reachable by `parent_pid` from `self_pid` or Ollama roots (pre-filter before `OpenProcess`).
pub fn candidate_pids(procs: &[ProcInfo], self_pid: u32) -> HashSet<u32> {
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for p in procs {
        children.entry(p.parent_pid).or_default().push(p.pid);
    }
    let mut visited = HashSet::new();
    let mut queue: VecDeque<u32> = procs
        .iter()
        .filter(|p| (p.pid == self_pid || is_ollama_exe(&p.exe_name)) && visited.insert(p.pid))
        .map(|p| p.pid)
        .collect();
    while let Some(pid) = queue.pop_front() {
        for &kid in children.get(&pid).into_iter().flatten() {
            if visited.insert(kid) {
                queue.push_back(kid);
            }
        }
    }
    visited
}

/// Exact `own` PIDs: `self_pid`, Ollama roots, and descendants created at or after their parent.
pub fn collect_own_pids(procs: &[ProcInfo], self_pid: u32) -> HashSet<u32> {
    let mut children: HashMap<u32, Vec<&ProcInfo>> = HashMap::new();
    for p in procs {
        children.entry(p.parent_pid).or_default().push(p);
    }
    let mut visited = HashSet::new();
    let mut queue: VecDeque<(u32, Option<u64>)> = procs
        .iter()
        .filter(|p| (p.pid == self_pid || is_ollama_exe(&p.exe_name)) && visited.insert(p.pid))
        .map(|p| (p.pid, p.creation_time))
        .collect();
    while let Some((pid, parent_created)) = queue.pop_front() {
        let Some(p_ct) = parent_created else {
            continue;
        };
        for kid in children.get(&pid).into_iter().flatten() {
            if kid.creation_time.is_some_and(|c_ct| c_ct >= p_ct) && visited.insert(kid.pid) {
                queue.push_back((kid.pid, kid.creation_time));
            }
        }
    }
    visited
}

/// Whole-computer CPU utilization (0–100) from two `GetSystemTimes` readings.
pub fn system_cpu_pct(prev: SystemTimes, curr: SystemTimes) -> Option<f64> {
    let d_idle = curr.idle.saturating_sub(prev.idle);
    let d_kernel = curr.kernel.saturating_sub(prev.kernel);
    let d_user = curr.user.saturating_sub(prev.user);
    let total = d_kernel.saturating_add(d_user);
    if total == 0 {
        return None;
    }
    let busy = total.saturating_sub(d_idle);
    Some((busy as f64 / total as f64 * 100.0).clamp(0.0, 100.0))
}

/// `own` CPU utilization as 0–100 of the whole computer (divided by logical core count).
pub fn own_cpu_pct(
    prev: &HashMap<(u32, u64), u64>,
    prev_wall_ft: u64,
    curr: &[&ProcInfo],
    elapsed_100ns: u64,
    logical_cpus: usize,
) -> Option<f64> {
    if elapsed_100ns == 0 || logical_cpus == 0 {
        return None;
    }
    let mut seen = HashSet::with_capacity(curr.len());
    let mut delta: u64 = 0;
    for p in curr {
        if !seen.insert(p.pid) {
            continue;
        }
        let (Some(ct), Some(cpu)) = (p.creation_time, p.cpu_time) else {
            continue;
        };
        if let Some(&old_cpu) = prev.get(&(p.pid, ct)) {
            delta = delta.saturating_add(cpu.saturating_sub(old_cpu));
        } else if ct >= prev_wall_ft {
            delta = delta.saturating_add(cpu);
        }
    }
    let capacity = elapsed_100ns as f64 * logical_cpus as f64;
    Some((delta as f64 / capacity * 100.0).clamp(0.0, 100.0))
}

/// Total working set (MiB) across unique `own` processes.
pub fn own_ram_mb(curr: &[&ProcInfo]) -> u64 {
    let mut seen = HashSet::with_capacity(curr.len());
    let bytes: u64 = curr
        .iter()
        .filter(|p| seen.insert(p.pid))
        .map(|p| p.ram_bytes)
        .sum();
    bytes / MIB
}

/// Current wall-clock time in Windows FILETIME 100-ns units (same epoch as `GetProcessTimes`).
pub fn now_filetime() -> u64 {
    let unix_100ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_nanos() / 100) as u64)
        .unwrap_or(0);
    unix_100ns.saturating_add(WINDOWS_TO_UNIX_100NS)
}
