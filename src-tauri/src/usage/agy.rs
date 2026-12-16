//! Antigravity plan limits from its own `agy usage --json` command
//! (no model call, no tokens; 2O only reads what agy prints).

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use super::Limit;
use crate::command::resolve::resolve_program;

const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgyGroup {
    pub name: String,
    pub five_hour: Option<Limit>,
    pub weekly: Option<Limit>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgyUsage {
    pub groups: Vec<AgyGroup>,
    pub at_ms: u64,
}

/// "2026-12-21T13:35:34Z" (UTC, optional fraction) → milliseconds since the epoch.
pub fn iso_ms(s: &str) -> Option<u64> {
    let s = s.strip_suffix('Z')?;
    let (date, time) = s.split_once('T')?;
    let d: Vec<i64> = date
        .split('-')
        .map(|x| x.parse().ok())
        .collect::<Option<_>>()?;
    let time = time.split('.').next()?;
    let t: Vec<i64> = time
        .split(':')
        .map(|x| x.parse().ok())
        .collect::<Option<_>>()?;
    let ([y, m, day], [hh, mm, ss]) = (d.as_slice(), t.as_slice()) else {
        return None;
    };
    // Days from 1970-01-01 (proleptic Gregorian calendar).
    let y = if *m <= 2 { y - 1 } else { *y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hh * 3600 + mm * 60 + ss;
    u64::try_from(secs * 1000).ok()
}

fn limit(bucket: &Value) -> Option<Limit> {
    let left = bucket["remaining_fraction"].as_f64()?;
    Some(Limit {
        used_pct: ((1.0 - left) * 100.0).clamp(0.0, 100.0),
        resets_at_ms: bucket["reset_time"].as_str().and_then(iso_ms),
    })
}

pub fn parse(json: &str, now_ms: u64) -> Option<AgyUsage> {
    let v: Value = serde_json::from_str(json).ok()?;
    let groups = v["command"]["data"]["groups"].as_array()?;
    let groups = groups
        .iter()
        .map(|g| {
            let buckets = g["buckets"].as_array().cloned().unwrap_or_default();
            let find = |w: &str| buckets.iter().find(|b| b["window"] == w).and_then(limit);
            AgyGroup {
                name: g["name"].as_str().unwrap_or("Models").to_string(),
                five_hour: find("5h"),
                weekly: find("weekly"),
            }
        })
        .collect();
    Some(AgyUsage {
        groups,
        at_ms: now_ms,
    })
}

/// Runs `agy usage --json` without a console window, for at most 20 seconds.
pub fn fetch(now_ms: u64) -> Result<AgyUsage, String> {
    let program = resolve_program("agy").ok_or("Program not found: agy")?;
    let mut cmd = Command::new(program);
    cmd.args(["usage", "--json"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let mut stdout = child.stdout.take().ok_or("No output from agy")?;
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stdout.read_to_string(&mut s);
        s
    });
    let start = Instant::now();
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if start.elapsed() > TIMEOUT {
            let _ = child.kill();
            return Err("agy usage did not answer in time".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let out = reader.join().map_err(|_| "Could not read agy output")?;
    parse(&out, now_ms).ok_or_else(|| "Unexpected agy usage output".into())
}

#[cfg(test)]
#[path = "agy_tests.rs"]
mod tests;
