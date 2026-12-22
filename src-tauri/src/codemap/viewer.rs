//! The command that serves a project's graph on this computer only, and its address.

use std::net::TcpListener;
use std::path::Path;

use super::status::graph_file;
use super::MapViewer;

/// The pinned viewer: the newest release that ships the viewer file.
pub const VIEWER_VERSION: &str = "v2.10.6";

const RELEASES: &str = "https://github.com/KnowifyLab/Understand-Anything/releases/download";

/// A PowerShell literal string. PowerShell also ends it at typographic quotes,
/// which are legal in Windows folder names, so those are doubled too.
fn ps_quote(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        if matches!(c, '\'' | '\u{2018}'..='\u{201B}') {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

/// The project path never passes through npx or cmd.exe (which would split it at
/// `&`): the terminal moves there and the viewer gets ".". `npx.cmd`, because the
/// `npx.ps1` next to it is blocked by the default execution policy.
fn command_line(project: &Path, port: u16, token: &str) -> String {
    let dir = ps_quote(&project.to_string_lossy());
    format!(
        "Set-Location -LiteralPath {dir} -ErrorAction Stop; \
         $env:UNDERSTAND_ACCESS_TOKEN='{token}'; \
         npx.cmd --yes {RELEASES}/{VIEWER_VERSION}/understand-anything-viewer.tgz . \
         --port {port} --no-open"
    )
}

/// A port nothing listens on right now.
fn free_port() -> std::io::Result<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

pub fn prepare_viewer(project: &Path) -> Result<MapViewer, String> {
    if graph_file(project).is_none() {
        return Err("This project has no code map yet".into());
    }
    let port = free_port().map_err(|e| format!("No free port for the map viewer: {e}"))?;
    let token = uuid::Uuid::new_v4().to_string();
    Ok(MapViewer {
        command: command_line(project, port, &token),
        url: format!("http://127.0.0.1:{port}/?token={token}"),
    })
}

#[cfg(test)]
#[path = "viewer_tests.rs"]
mod tests;
