//! Pure GPU counter parsing and Task-Manager-style aggregation (engine max, primary adapter by VRAM).

use std::collections::{HashMap, HashSet};

const MIB: u64 = 1024 * 1024;

/// GPU and dedicated VRAM numbers from one PDH sample, for the primary adapter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuSnapshot {
    pub gpu_pct: Option<f64>,
    pub vram_used_mb: Option<u64>,
    pub own_gpu_pct: Option<f64>,
    pub own_vram_mb: Option<u64>,
}

/// Extracts `<pid>` from a PDH instance starting with `pid_<pid>_...`.
pub fn parse_pid(instance: &str) -> Option<u32> {
    let rest = instance.strip_prefix("pid_")?;
    let end = rest.find('_')?;
    rest[..end].parse().ok()
}

/// Extracts `luid_<hi>_<lo>_phys_<n>` from a PDH GPU instance name.
pub fn parse_adapter_key(instance: &str) -> Option<&str> {
    let start = if instance.starts_with("luid_") {
        0
    } else {
        instance.find("_luid_").map(|i| i + 1)?
    };
    let from_luid = &instance[start..];
    let phys_pos = from_luid.find("_phys_")?;
    let after_phys = &from_luid[phys_pos + "_phys_".len()..];
    let digits = after_phys
        .bytes()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if digits == 0 {
        return None;
    }
    Some(&from_luid[..phys_pos + "_phys_".len() + digits])
}

/// Extracts `eng_<n>...` (engine id and type) from a `\GPU Engine(*)` instance name.
pub fn parse_engine_key(instance: &str) -> Option<&str> {
    let adapter = parse_adapter_key(instance)?;
    let offset = (adapter.as_ptr() as usize) - (instance.as_ptr() as usize) + adapter.len();
    let tail = &instance[offset..];
    let eng = tail.strip_prefix("_eng_")?;
    if !eng.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(&tail[1..])
}

/// Picks the adapter with the highest Dedicated Usage and aggregates GPU% and VRAM for total and `own_pids`.
pub fn compute(
    adapter_mem: &[(String, i64)],
    process_mem: &[(String, i64)],
    engine_util: &[(String, f64)],
    own_pids: &HashSet<u32>,
) -> GpuSnapshot {
    let mut adapters: HashMap<&str, u64> = HashMap::new();
    for (name, bytes) in adapter_mem {
        if let Some(key) = parse_adapter_key(name) {
            let val = (*bytes).max(0) as u64;
            let entry = adapters.entry(key).or_insert(0);
            *entry = (*entry).max(val);
        }
    }
    let Some((best_adapter, best_bytes)) = adapters
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)))
    else {
        return GpuSnapshot::default();
    };

    let mut own_vram_bytes: u64 = 0;
    for (name, bytes) in process_mem {
        if parse_adapter_key(name) == Some(best_adapter)
            && parse_pid(name).is_some_and(|pid| own_pids.contains(&pid))
        {
            own_vram_bytes = own_vram_bytes.saturating_add((*bytes).max(0) as u64);
        }
    }

    let mut total_by_eng: HashMap<&str, f64> = HashMap::new();
    let mut own_by_eng: HashMap<&str, f64> = HashMap::new();
    let mut any_engine = false;
    for (name, pct) in engine_util {
        if !pct.is_finite() || parse_adapter_key(name) != Some(best_adapter) {
            continue;
        }
        let (Some(pid), Some(eng)) = (parse_pid(name), parse_engine_key(name)) else {
            continue;
        };
        any_engine = true;
        let v = pct.max(0.0);
        *total_by_eng.entry(eng).or_insert(0.0) += v;
        if own_pids.contains(&pid) {
            *own_by_eng.entry(eng).or_insert(0.0) += v;
        }
    }

    let (gpu_pct, own_gpu_pct) = if any_engine {
        let total = total_by_eng
            .values()
            .copied()
            .fold(0.0_f64, f64::max)
            .clamp(0.0, 100.0);
        let own = own_by_eng
            .values()
            .copied()
            .fold(0.0_f64, f64::max)
            .clamp(0.0, 100.0);
        (Some(total), Some(own))
    } else {
        (None, None)
    };

    GpuSnapshot {
        gpu_pct,
        vram_used_mb: Some(best_bytes / MIB),
        own_gpu_pct,
        own_vram_mb: Some(own_vram_bytes / MIB),
    }
}
