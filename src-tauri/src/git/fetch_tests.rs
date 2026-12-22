use std::io::{ErrorKind, Write};
use std::net::TcpListener;

use super::super::remote::tests::{git, team};
use super::*;

#[test]
fn fetch_stops_a_silent_server_and_its_helper() {
    let (_tmp, mine, _) = team();
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/r.git", server.local_addr().unwrap());
    git(&mine, &["remote", "set-url", "origin", &url]);
    let e = fetch_within(&mine, Duration::from_secs(3)).unwrap_err();
    assert_eq!(e.to_string(), "git fetch failed: no answer in 3 s");
    // The helper process is gone too, so its connection ends.
    let (mut conn, _) = server.accept().unwrap();
    conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    if let Err(e) = conn.read_to_end(&mut Vec::new()) {
        assert!(!matches!(
            e.kind(),
            ErrorKind::WouldBlock | ErrorKind::TimedOut
        ));
    }
}

#[test]
fn fetch_fails_instead_of_asking_for_a_password() {
    let (_tmp, mine, _) = team();
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/r.git", server.local_addr().unwrap());
    git(&mine, &["remote", "set-url", "origin", &url]);
    std::thread::spawn(move || {
        for mut conn in server.incoming().flatten() {
            let _ = conn.read(&mut [0; 4096]);
            let _ = conn.write_all(b"HTTP/1.1 401 No\r\nWWW-Authenticate: Basic realm=\"x\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
    });
    let e = fetch_within(&mine, Duration::from_secs(30)).unwrap_err();
    assert!(e.to_string().contains("terminal prompts disabled"), "{e}");
}
