//! Graphics cards and RAM of the computer 2O runs on, for choosing a local model. Nothing is hard-coded:
//! `nvidia-smi` first, then the display-adapter registry keys (`HardwareInformation.qwMemorySize`, 64-bit, any vendor).
//! `Win32_VideoController.AdapterRAM` is not used: it is 32-bit and reports 4 GB on an 8 GB card.
//! Cards without memory (virtual adapters such as spacedesk) are left out.

mod nvidia;
pub(crate) mod ram;
mod registry;
pub(crate) mod run;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

pub use nvidia::parse as parse_nvidia_smi;
pub use registry::{combine as combine_registry, parse_values as parse_registry_values};

/// Where the numbers of one card came from.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum GpuSource {
    NvidiaSmi,
    Registry,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    pub vram_mb: Option<u64>,
    /// Free memory right now; only `nvidia-smi` reports it.
    pub free_mb: Option<u64>,
    pub source: GpuSource,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub gpus: Vec<Gpu>,
    /// Installed RAM; 0 when it could not be read.
    pub ram_mb: u64,
}

/// Drops cards with no or zero memory (virtual display adapters).
pub fn keep_real(gpus: Vec<Gpu>) -> Vec<Gpu> {
    gpus.into_iter()
        .filter(|g| g.vram_mb.is_some_and(|mb| mb > 0))
        .collect()
}

/// `nvidia-smi` cards when it runs and finds any, otherwise the registry.
pub fn pick(nvidia: Option<Vec<Gpu>>, registry: impl FnOnce() -> Vec<Gpu>) -> Vec<Gpu> {
    match nvidia.map(keep_real) {
        Some(gpus) if !gpus.is_empty() => gpus,
        _ => keep_real(registry()),
    }
}

/// Reads this computer's cards and RAM. Blocking (runs `nvidia-smi` / `reg`); call off the UI thread.
pub fn detect() -> Hardware {
    Hardware {
        gpus: pick(nvidia::query(), registry::query),
        ram_mb: ram::total_mb().unwrap_or(0),
    }
}
