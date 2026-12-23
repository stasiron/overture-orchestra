//! Live CPU, RAM, GPU and VRAM usage for the whole computer and for 2O + Ollama.

pub mod gpu;
pub mod pdh;
pub mod processes;
#[cfg(windows)]
mod win_ffi;
#[cfg(windows)]
mod win_proc;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_gpu;

use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::pty::now_ms;

/// Share of CPU, RAM, GPU and VRAM belonging to 2O, its agents, WebView2 and Ollama.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct OwnUsage {
    pub cpu_pct: Option<f64>,
    pub ram_mb: Option<u64>,
    pub gpu_pct: Option<f64>,
    pub vram_mb: Option<u64>,
}

/// One live usage reading for the whole computer and `own`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct UsageSample {
    pub ts_ms: u64,
    pub cpu_pct: Option<f64>,
    pub ram_used_mb: Option<u64>,
    pub ram_total_mb: Option<u64>,
    pub gpu_pct: Option<f64>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub own: OwnUsage,
}

#[cfg(windows)]
#[derive(Default)]
struct MonitorState {
    pdh_init: bool,
    pdh: Option<pdh::PdhQuery>,
    vram_total_mb: Option<Option<u64>>,
    prev_cpu: Option<win_proc::PrevCpu>,
}

#[cfg(not(windows))]
#[derive(Default)]
struct MonitorState;

/// Stateful sampler kept in Tauri app state under a Mutex; releases PDH handles on drop.
pub struct Monitor {
    state: Mutex<MonitorState>,
}

impl Default for Monitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Monitor {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(MonitorState::default()),
        }
    }

    #[cfg(windows)]
    pub fn sample(&self) -> UsageSample {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let ts_ms = now_ms();
        let vram_total_mb = *st.vram_total_mb.get_or_insert_with(|| {
            crate::hardware::detect()
                .gpus
                .into_iter()
                .filter_map(|g| g.vram_mb)
                .max()
        });
        if !st.pdh_init {
            st.pdh_init = true;
            st.pdh = pdh::PdhQuery::open();
        }
        let ram = crate::hardware::ram::usage();
        let sys = win_proc::system_times();
        let self_pid = std::process::id();
        let snap = win_proc::snapshot_own_candidates(self_pid);
        let procs = snap.as_deref().unwrap_or(&[]);
        let own_pids = processes::collect_own_pids(procs, self_pid);
        let own_procs: Vec<_> = procs.iter().filter(|p| own_pids.contains(&p.pid)).collect();
        let (cpu_pct, own_cpu_pct) = win_proc::update_cpu(&mut st.prev_cpu, sys, &own_procs);
        let gpu_snap = st
            .pdh
            .as_ref()
            .map(|q| {
                let raw = q.collect();
                gpu::compute(
                    &raw.adapter_mem,
                    &raw.process_mem,
                    &raw.engine_util,
                    &own_pids,
                )
            })
            .unwrap_or_default();
        UsageSample {
            ts_ms,
            cpu_pct,
            ram_used_mb: ram.map(|r| r.used_mb),
            ram_total_mb: ram.map(|r| r.total_mb),
            gpu_pct: gpu_snap.gpu_pct,
            vram_used_mb: gpu_snap.vram_used_mb,
            vram_total_mb,
            own: OwnUsage {
                cpu_pct: own_cpu_pct,
                ram_mb: snap.as_ref().map(|_| processes::own_ram_mb(&own_procs)),
                gpu_pct: gpu_snap.own_gpu_pct,
                vram_mb: gpu_snap.own_vram_mb,
            },
        }
    }

    #[cfg(not(windows))]
    pub fn sample(&self) -> UsageSample {
        let _guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        UsageSample {
            ts_ms: now_ms(),
            ..Default::default()
        }
    }
}
