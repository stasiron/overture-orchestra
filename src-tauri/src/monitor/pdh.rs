//! Windows PDH (pdh.dll) wrapper for GPU engine utilization and dedicated VRAM counters.

/// Raw formatted counter values collected in a single PDH tick.
#[derive(Default, Debug)]
pub struct PdhSamples {
    pub adapter_mem: Vec<(String, i64)>,
    pub process_mem: Vec<(String, i64)>,
    pub engine_util: Vec<(String, f64)>,
}

#[cfg(windows)]
mod imp {
    use super::PdhSamples;
    use crate::monitor::win_ffi::{
        PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhFmtCounterValue,
        PdhFmtCounterValueItemW, PdhGetFormattedCounterArrayW, PdhOpenQueryW, ERROR_SUCCESS,
        PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_DOUBLE, PDH_FMT_LARGE, PDH_MORE_DATA,
    };

    /// Open PDH query holding wildcard GPU counters; closes the query on drop.
    pub struct PdhQuery {
        query: isize,
        engine: Option<isize>,
        proc_mem: Option<isize>,
        adapter_mem: Option<isize>,
    }

    impl Drop for PdhQuery {
        fn drop(&mut self) {
            // SAFETY: `self.query` is a valid handle from `PdhOpenQueryW`, closed once on drop.
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }

    impl PdhQuery {
        pub fn open() -> Option<Self> {
            let mut query: isize = 0;
            // SAFETY: null data source opens a real-time query and writes a handle into `query`.
            if unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) } != ERROR_SUCCESS {
                return None;
            }
            let engine = add_counter(query, r"\GPU Engine(*)\Utilization Percentage");
            let proc_mem = add_counter(query, r"\GPU Process Memory(*)\Dedicated Usage");
            let adapter_mem = add_counter(query, r"\GPU Adapter Memory(*)\Dedicated Usage");
            let q = Self {
                query,
                engine,
                proc_mem,
                adapter_mem,
            };
            (q.engine.is_some() || q.proc_mem.is_some() || q.adapter_mem.is_some()).then_some(q)
        }

        pub fn collect(&self) -> PdhSamples {
            // SAFETY: `self.query` is open for the lifetime of `self`.
            if unsafe { PdhCollectQueryData(self.query) } != ERROR_SUCCESS {
                return PdhSamples::default();
            }
            PdhSamples {
                adapter_mem: self.adapter_mem.map(read_larges).unwrap_or_default(),
                process_mem: self.proc_mem.map(read_larges).unwrap_or_default(),
                engine_util: self.engine.map(read_doubles).unwrap_or_default(),
            }
        }
    }

    fn add_counter(query: isize, path: &str) -> Option<isize> {
        let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
        let mut counter: isize = 0;
        // SAFETY: `query` is open and `wide` is a null-terminated UTF-16 counter path.
        let status = unsafe { PdhAddEnglishCounterW(query, wide.as_ptr(), 0, &mut counter) };
        (status == ERROR_SUCCESS).then_some(counter)
    }

    fn read_doubles(counter: isize) -> Vec<(String, f64)> {
        read_array(counter, PDH_FMT_DOUBLE, |v| {
            // SAFETY: `PDH_FMT_DOUBLE` populates `double_value` for valid items.
            unsafe { v.value.double_value }
        })
    }

    fn read_larges(counter: isize) -> Vec<(String, i64)> {
        read_array(counter, PDH_FMT_LARGE, |v| {
            // SAFETY: `PDH_FMT_LARGE` populates `large_value` for valid items.
            unsafe { v.value.large_value }
        })
    }

    fn read_array<T>(
        counter: isize,
        format: u32,
        extract: impl Fn(&PdhFmtCounterValue) -> T,
    ) -> Vec<(String, T)> {
        let (mut buf_size, mut count) = (0u32, 0u32);
        // SAFETY: null buffer queries the required byte size for the last collected sample.
        let st = unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                format,
                &mut buf_size,
                &mut count,
                std::ptr::null_mut(),
            )
        };
        if st != PDH_MORE_DATA || buf_size == 0 || count == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u64; (buf_size as usize).div_ceil(std::mem::size_of::<u64>())];
        let ptr = buf.as_mut_ptr().cast::<PdhFmtCounterValueItemW>();
        // SAFETY: `buf` is 8-byte aligned (>= item align) and at least `buf_size` bytes long.
        let st = unsafe {
            PdhGetFormattedCounterArrayW(counter, format, &mut buf_size, &mut count, ptr)
        };
        if st != ERROR_SUCCESS {
            return Vec::new();
        }
        // SAFETY: on `ERROR_SUCCESS`, PDH initialized `count` items inside `buf`.
        let items = unsafe { std::slice::from_raw_parts(ptr, count as usize) };
        items
            .iter()
            .filter(|i| {
                let c = i.fmt_value.c_status;
                (c == PDH_CSTATUS_VALID_DATA || c == PDH_CSTATUS_NEW_DATA) && !i.name.is_null()
            })
            .map(|i| (wide_to_string(i.name), extract(&i.fmt_value)))
            .collect()
    }

    fn wide_to_string(ptr: *const u16) -> String {
        let mut len = 0usize;
        // SAFETY: PDH writes null-terminated UTF-16 instance names inside the caller buffer.
        unsafe {
            while *ptr.add(len) != 0 {
                len += 1;
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
        }
    }
}

#[cfg(windows)]
pub use imp::PdhQuery;
