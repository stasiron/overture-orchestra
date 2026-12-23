//! Installed and used RAM through `GlobalMemoryStatusEx` (kernel32), declared here so no new crate is needed.

/// Physical RAM of this computer in MiB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RamUsage {
    pub used_mb: u64,
    pub total_mb: u64,
}

#[cfg(windows)]
pub fn usage() -> Option<RamUsage> {
    /// `MEMORYSTATUSEX`; only `total_phys` and `avail_phys` are read, the rest must exist for the layout.
    #[repr(C)]
    #[derive(Default)]
    #[allow(dead_code)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut status = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is a correctly sized, initialised MEMORYSTATUSEX with `length` set, as the API requires.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0).then(|| RamUsage {
        used_mb: status.total_phys.saturating_sub(status.avail_phys) / (1024 * 1024),
        total_mb: status.total_phys / (1024 * 1024),
    })
}

#[cfg(not(windows))]
pub fn usage() -> Option<RamUsage> {
    None
}

pub fn total_mb() -> Option<u64> {
    usage().map(|u| u.total_mb)
}
