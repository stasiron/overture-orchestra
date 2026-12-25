//! Whether `OLLAMA_HOST` keeps `ollama run` on this computer.

/// `value` = the variable, read the way Ollama does: `[scheme://]host[:port][/path]`, quotes ignored.
pub fn is_local_host(value: &str) -> bool {
    let value = value.trim().trim_matches(['"', '\'']).trim();
    let value = value.split_once("://").map_or(value, |(_, rest)| rest);
    let value = value.split('/').next().unwrap_or_default();
    let host = match value.strip_prefix('[') {
        Some(rest) => match rest.split_once(']') {
            Some((host, port)) if port.is_empty() || port.starts_with(':') => host,
            _ => return false,
        },
        // One colon separates the port; more are a bare IPv6 address.
        None if value.matches(':').count() == 1 => value.split(':').next().unwrap_or_default(),
        None => value,
    };
    ["", "localhost", "127.0.0.1", "::1", "0.0.0.0"]
        .iter()
        .any(|local| host.eq_ignore_ascii_case(local))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_computer() {
        for local in [
            "",
            "localhost",
            "LocalHost:11434",
            "127.0.0.1",
            "http://127.0.0.1:11434/",
            "\"0.0.0.0:11434\"",
            ":11434",
            "::1",
            "[::1]",
            "[::1]:11434",
        ] {
            assert!(is_local_host(local), "{local}");
        }
        for remote in [
            "example.com",
            "https://ollama.com",
            "192.168.1.5:11434",
            "localhost.evil.com",
            "localhost@evil.com",
            "127.0.0.1.nip.io",
            "[::1]evil",
            "[2001:db8::1]:11434",
            "2001:db8::1",
        ] {
            assert!(!is_local_host(remote), "{remote}");
        }
    }
}
