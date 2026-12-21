//! `nvidia-smi --query-gpu=name,memory.total,memory.free --format=csv,noheader`
//! prints one line per card: `NVIDIA GeForce RTX 3060 Ti, 8192 MiB, 5250 MiB`.

use super::{run, Gpu, GpuSource};

pub const ARGS: [&str; 2] = [
    "--query-gpu=name,memory.total,memory.free",
    "--format=csv,noheader",
];

/// `8192 MiB` → 8192; `[N/A]` or anything else → `None`.
fn mib(field: &str) -> Option<u64> {
    let f = field.trim();
    f.strip_suffix("MiB").unwrap_or(f).trim().parse().ok()
}

/// One `Gpu` per line; the name may itself contain commas, so the two numbers are taken from the right.
pub fn parse(out: &str) -> Vec<Gpu> {
    out.lines()
        .filter_map(|line| {
            let mut parts = line.rsplitn(3, ',');
            let free = parts.next()?;
            let total = parts.next()?;
            let name = parts.next()?.trim();
            (!name.is_empty()).then(|| Gpu {
                name: name.to_string(),
                vram_mb: mib(total),
                free_mb: mib(free),
                source: GpuSource::NvidiaSmi,
            })
        })
        .collect()
}

/// `None` when `nvidia-smi` is missing or fails (no NVIDIA card or driver).
pub fn query() -> Option<Vec<Gpu>> {
    run::quiet("nvidia-smi", &ARGS).map(|out| parse(&out))
}
