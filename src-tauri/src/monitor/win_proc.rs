//! Windows process enumeration, process times/memory and system CPU times via kernel32.

use std::collections::HashMap;
use std::ffi::c_void;
use std::time::Instant;

use super::processes::{
    candidate_pids, now_filetime, own_cpu_pct, system_cpu_pct, ProcInfo, SystemTimes,
};
use super::win_ffi::{
    CloseHandle, CreateToolhelp32Snapshot, FileTime, GetProcessTimes, GetSystemTimes,
    K32GetProcessMemoryInfo, OpenProcess, Process32FirstW, Process32NextW, ProcessEntry32W,
    ProcessMemoryCounters, INVALID_HANDLE, PROCESS_QUERY_LIMITED_INFORMATION, TH32CS_SNAPPROCESS,
};

struct WinHandle(*mut c_void);

impl Drop for WinHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE {
            // SAFETY: `self.0` is an owned Win32 handle closed exactly once on drop.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

/// Reads whole-computer idle, kernel (includes idle) and user times from `GetSystemTimes`.
pub fn system_times() -> Option<SystemTimes> {
    let [mut idle, mut kernel, mut user] = [FileTime::default(); 3];
    // SAFETY: pointers refer to valid, writable `FileTime` locals.
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    (ok != 0).then(|| SystemTimes {
        idle: idle.to_u64(),
        kernel: kernel.to_u64(),
        user: user.to_u64(),
    })
}

/// Lists candidate `own` processes (2O, Ollama and descendants) and reads their times and working set.
pub fn snapshot_own_candidates(self_pid: u32) -> Option<Vec<ProcInfo>> {
    // SAFETY: `TH32CS_SNAPPROCESS` with pid 0 takes a process snapshot; closed via `WinHandle`.
    let snap = WinHandle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) });
    if snap.0.is_null() || snap.0 == INVALID_HANDLE {
        return None;
    }
    let mut entry = ProcessEntry32W::new();
    let mut raw = Vec::new();
    // SAFETY: `snap.0` is a valid snapshot handle and `entry.size` is set to the struct size.
    if unsafe { Process32FirstW(snap.0, &mut entry) } != 0 {
        loop {
            let len = entry.exe_file.iter().position(|&c| c == 0).unwrap_or(260);
            raw.push(ProcInfo {
                pid: entry.process_id,
                parent_pid: entry.parent_process_id,
                exe_name: String::from_utf16_lossy(&entry.exe_file[..len]),
                creation_time: None,
                cpu_time: None,
                ram_bytes: 0,
            });
            // SAFETY: `snap.0` is still open and `entry.size` remains initialized.
            if unsafe { Process32NextW(snap.0, &mut entry) } == 0 {
                break;
            }
        }
    }
    let candidates = candidate_pids(&raw, self_pid);
    Some(
        raw.into_iter()
            .filter(|p| candidates.contains(&p.pid))
            .filter_map(|mut p| fill_proc_stats(&mut p).then_some(p))
            .collect(),
    )
}

fn fill_proc_stats(proc: &mut ProcInfo) -> bool {
    // SAFETY: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION` returns null on failure; closed via `WinHandle`.
    let handle = WinHandle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, proc.pid) });
    if handle.0.is_null() {
        return false;
    }
    let [mut creation, mut exit, mut kernel, mut user] = [FileTime::default(); 4];
    // SAFETY: `handle.0` is a valid process handle and all pointers are valid locals.
    if unsafe { GetProcessTimes(handle.0, &mut creation, &mut exit, &mut kernel, &mut user) } != 0 {
        proc.creation_time = Some(creation.to_u64());
        proc.cpu_time = Some(kernel.to_u64().saturating_add(user.to_u64()));
    }
    let mut mem = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        ..Default::default()
    };
    // SAFETY: `handle.0` is a valid process handle and `mem.cb` is set to the struct size.
    if unsafe { K32GetProcessMemoryInfo(handle.0, &mut mem, mem.cb) } != 0 {
        proc.ram_bytes = mem.working_set_size as u64;
    }
    true
}

/// Previous CPU measurement kept between samples.
pub struct PrevCpu {
    system: SystemTimes,
    at: Instant,
    wall_ft: u64,
    procs: HashMap<(u32, u64), u64>,
}

/// Computes whole-computer and `own` CPU% against the previous sample and updates `prev_slot`.
pub fn update_cpu(
    prev_slot: &mut Option<PrevCpu>,
    sys: Option<SystemTimes>,
    own_procs: &[&ProcInfo],
) -> (Option<f64>, Option<f64>) {
    let at = Instant::now();
    let wall_ft = now_filetime();
    let cpus = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let res = match (prev_slot.as_ref(), sys) {
        (Some(prev), Some(curr)) => {
            let elapsed = (at.saturating_duration_since(prev.at).as_nanos() / 100) as u64;
            (
                system_cpu_pct(prev.system, curr),
                own_cpu_pct(&prev.procs, prev.wall_ft, own_procs, elapsed, cpus),
            )
        }
        _ => (None, None),
    };
    if let Some(system) = sys {
        let procs = own_procs
            .iter()
            .filter_map(|p| Some(((p.pid, p.creation_time?), p.cpu_time?)))
            .collect();
        *prev_slot = Some(PrevCpu {
            system,
            at,
            wall_ft,
            procs,
        });
    }
    res
}
