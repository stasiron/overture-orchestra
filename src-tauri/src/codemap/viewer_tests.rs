use super::*;

#[test]
fn command_and_url_share_port_and_token() {
    let dir = tempfile::tempdir().unwrap();
    assert!(prepare_viewer(dir.path()).is_err());
    std::fs::create_dir_all(dir.path().join(".ua")).unwrap();
    std::fs::write(dir.path().join(".ua/knowledge-graph.json"), "{}").unwrap();

    let v = prepare_viewer(dir.path()).unwrap();
    let rest = v.url.strip_prefix("http://127.0.0.1:").unwrap();
    let (port, token) = rest.split_once("/?token=").unwrap();
    assert!(port.parse::<u16>().unwrap() > 0);
    assert_eq!(uuid::Uuid::parse_str(token).unwrap().get_version_num(), 4);
    assert!(v
        .command
        .contains(&format!("$env:UNDERSTAND_ACCESS_TOKEN='{token}'; ")));
    assert!(v.command.ends_with(&format!(" . --port {port} --no-open")));
    assert!(v
        .command
        .contains("/releases/download/v2.10.6/understand-anything-viewer.tgz "));
    assert!(!v.command.contains('\n'));
}

#[test]
fn quotes_spaces_and_apostrophes() {
    assert_eq!(ps_quote(r"C:\My Work"), r"'C:\My Work'");
    assert_eq!(ps_quote("O'Brien"), "'O''Brien'");
    assert_eq!(ps_quote("a\u{2019}b"), "'a\u{2019}\u{2019}b'");
}

/// Real PowerShell must end up in exactly that folder and run nothing from its name.
#[cfg(windows)]
#[test]
fn powershell_reads_the_path_literally() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("a b's \u{2019} [1] & $(x); `y %PATH%");
    std::fs::create_dir(&dir).unwrap();
    let line = command_line(&dir, 1, "t");
    let cd = &line[..line.find("$env:").unwrap()];
    let script =
        format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8; {cd}(Get-Location).ProviderPath");
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .unwrap();
    let got = String::from_utf8_lossy(&out.stdout);
    let name = dir.file_name().unwrap().to_string_lossy();
    assert!(got.trim().ends_with(name.as_ref()), "{got}");
}
