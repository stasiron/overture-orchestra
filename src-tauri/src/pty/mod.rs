//! Pseudo-terminal sessions: output decoding, scrollback, attention detection.

pub mod attention;
mod entry;
pub mod limit;
pub mod manager;
pub mod ring;
pub mod session;
pub mod sink;
mod threads;
pub mod utf8;

pub use entry::SESSION_ENV;
pub use manager::{PtyError, SessionManager};
pub use session::{now_ms, SessionInfo, SessionKind, SessionStatus};
pub use sink::OutputSink;
