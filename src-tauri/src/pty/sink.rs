use super::session::SessionInfo;

/// Where session events go: the Tauri app in production, a channel in tests.
pub trait OutputSink: Send + Sync {
    /// Decoded terminal output of session `id`.
    fn output(&self, id: &str, data: &str);
    /// Session started, changed Running↔Waiting, or exited.
    fn status(&self, info: &SessionInfo);
}
