//! App version and the time of its last installation, for the sidebar.

use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    /// Unix milliseconds; `None` when the file time cannot be read.
    pub updated_ms: Option<u64>,
}

fn modified_ms(path: &Path) -> Option<u64> {
    let time = path.metadata().ok()?.modified().ok()?;
    let ms = time.duration_since(UNIX_EPOCH).ok()?.as_millis();
    u64::try_from(ms).ok()
}

/// The installer keeps the build time on the program but writes `uninstall.exe` anew on every
/// install, so that file has the update time. Without it (a dev build): the program's own time.
pub fn app_info(exe: &Path) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        updated_ms: modified_ms(&exe.with_file_name("uninstall.exe")).or_else(|| modified_ms(exe)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::time::Duration;

    fn touch(path: &Path, ms: u64) {
        let file = File::create(path).unwrap();
        file.set_modified(UNIX_EPOCH + Duration::from_millis(ms))
            .unwrap();
    }

    #[test]
    fn uninstaller_time_wins_over_program_time() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("app.exe");
        assert_eq!(app_info(&exe).updated_ms, None);
        touch(&exe, 1_700_000_000_000);
        assert_eq!(app_info(&exe).updated_ms, Some(1_700_000_000_000));
        touch(&dir.path().join("uninstall.exe"), 1_700_000_300_000);
        let info = app_info(&exe);
        assert_eq!(info.updated_ms, Some(1_700_000_300_000));
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    }
}
