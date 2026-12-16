//! Pseudo-terminal sessions: output decoding, scrollback, attention detection.

pub mod attention;
pub mod ring;
pub mod session;
pub mod sink;
pub mod utf8;

pub use session::{now_ms, SessionInfo, SessionKind, SessionStatus};
pub use sink::OutputSink;
