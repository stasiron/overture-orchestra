//! Append-only JSON lines, one file per month: `sessions-YYYY-MM.jsonl`.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use super::HistoryRecord;

/// Months kept besides the current one.
pub const KEEP_MONTHS: i64 = 6;
const PREFIX: &str = "sessions-";
const SUFFIX: &str = ".jsonl";

/// (year, month 1–12) of a time in milliseconds since the Unix epoch (UTC).
pub fn year_month(ts_ms: u64) -> (i64, u32) {
    // Civil-from-days (Howard Hinnant), proleptic Gregorian calendar.
    let z = (ts_ms / 86_400_000) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month)
}

fn month_index((y, m): (i64, u32)) -> i64 {
    y * 12 + i64::from(m) - 1
}

fn file_name(ym: (i64, u32)) -> String {
    format!("{PREFIX}{:04}-{:02}{SUFFIX}", ym.0, ym.1)
}

/// Month index of a history file name, None for any other file.
fn parse_name(name: &str) -> Option<i64> {
    let ym = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    let (y, m) = ym.split_once('-')?;
    let (y, m) = (y.parse::<i64>().ok()?, m.parse::<u32>().ok()?);
    (1..=12).contains(&m).then(|| month_index((y, m)))
}

pub struct HistoryLog {
    dir: PathBuf,
    write: Mutex<()>,
}

impl HistoryLog {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            write: Mutex::new(()),
        }
    }

    pub fn append(&self, r: &HistoryRecord) -> Result<(), String> {
        let line = serde_json::to_string(r).map_err(|e| e.to_string())?;
        let _guard = self.write.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join(file_name(year_month(r.ts_ms))))
            .map_err(|e| e.to_string())?;
        writeln!(f, "{line}").map_err(|e| e.to_string())
    }

    /// History files as (month index, path), oldest first.
    fn files(&self) -> Vec<(i64, PathBuf)> {
        let Ok(rd) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut v: Vec<(i64, PathBuf)> = rd
            .flatten()
            .filter_map(|e| Some((parse_name(e.file_name().to_str()?)?, e.path())))
            .collect();
        v.sort();
        v
    }

    /// Records at or after `from_ms`, oldest first. Broken lines are skipped.
    pub fn read_since(&self, from_ms: u64) -> Vec<HistoryRecord> {
        let first = month_index(year_month(from_ms));
        let mut out: Vec<HistoryRecord> = self
            .files()
            .into_iter()
            .filter(|(m, _)| *m >= first)
            .filter_map(|(_, p)| std::fs::read_to_string(p).ok())
            .flat_map(|text| {
                text.lines()
                    .filter_map(|l| serde_json::from_str::<HistoryRecord>(l).ok())
                    .collect::<Vec<_>>()
            })
            .filter(|r| r.ts_ms >= from_ms)
            .collect();
        out.sort_by_key(|r| r.ts_ms);
        out
    }

    /// Removes files of months more than `KEEP_MONTHS` before the month of `now_ms`.
    pub fn prune(&self, now_ms: u64) {
        let oldest = month_index(year_month(now_ms)) - KEEP_MONTHS;
        for (m, p) in self.files() {
            if m < oldest {
                // A file that cannot be removed is only kept a little longer.
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

#[cfg(test)]
#[path = "log_tests.rs"]
mod tests;
