//! Display adapters from the registry, for any vendor. `reg query <CLASS> /s /v <value>` prints:
//! ```text
//! HKEY_LOCAL_MACHINE\SYSTEM\...\{4d36e968-e325-11ce-bfc1-08002be10318}\0000
//!     HardwareInformation.qwMemorySize    REG_QWORD    0x200000000
//! ```
//! Adapter keys are the four-digit subkeys (`0000`, `0001`, …); `Properties` and others are ignored.

use std::collections::BTreeMap;

use super::{run, Gpu, GpuSource};

pub const CLASS: &str =
    r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
pub const NAME: &str = "DriverDesc";
pub const MEMORY: &str = "HardwareInformation.qwMemorySize";

const SEP: &str = "    ";

fn adapter_key(path: &str) -> Option<String> {
    let last = path.trim().rsplit('\\').next()?;
    (last.len() == 4 && last.bytes().all(|b| b.is_ascii_digit())).then(|| last.to_string())
}

/// Adapter key → (type, data) of the value called `name`, from `reg query` output.
pub fn parse_values(out: &str, name: &str) -> BTreeMap<String, (String, String)> {
    let mut found = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in out.lines() {
        if line.starts_with("HKEY_") {
            current = adapter_key(line);
            continue;
        }
        let Some(key) = &current else { continue };
        let mut parts = line.trim().splitn(3, SEP);
        let (Some(n), Some(t)) = (parts.next(), parts.next()) else {
            continue;
        };
        if n == name {
            let data = parts.next().unwrap_or("").trim().to_string();
            found.insert(key.clone(), (t.trim().to_string(), data));
        }
    }
    found
}

/// `REG_QWORD 0x200000000` (or `REG_DWORD`) → bytes. Other types are not read.
fn number(kind: &str, data: &str) -> Option<u64> {
    if kind != "REG_QWORD" && kind != "REG_DWORD" {
        return None;
    }
    u64::from_str_radix(data.strip_prefix("0x")?, 16).ok()
}

/// Joins the names and the memory sizes by adapter key; a card without memory gets `vram_mb: None`.
pub fn combine(names_out: &str, memory_out: &str) -> Vec<Gpu> {
    let memory = parse_values(memory_out, MEMORY);
    parse_values(names_out, NAME)
        .into_iter()
        .filter(|(_, (_, name))| !name.is_empty())
        .map(|(key, (_, name))| Gpu {
            vram_mb: memory
                .get(&key)
                .and_then(|(t, d)| number(t, d))
                .map(|bytes| bytes / (1024 * 1024)),
            name,
            free_mb: None,
            source: GpuSource::Registry,
        })
        .collect()
}

pub fn query() -> Vec<Gpu> {
    let read = |value: &str| run::quiet("reg", &["query", CLASS, "/s", "/v", value]);
    match read(NAME) {
        Some(names) => combine(&names, &read(MEMORY).unwrap_or_default()),
        None => Vec::new(),
    }
}
