#[cfg(windows)]
use super::*;
use super::{is_automation_title, is_opencli_program};

#[test]
fn opencli_silence_matchers_recognise_only_the_automation_window() {
    assert!(is_opencli_program("opencli"));
    assert!(is_opencli_program("opencli.cmd"));
    assert!(is_opencli_program(r"C:\tools\opencli.ps1"));
    assert!(!is_opencli_program("twitter"));
    assert!(!is_opencli_program("opencli-extra"));
    assert!(is_automation_title("about:blank - Google Chrome"));
    assert!(is_automation_title("Home / X - Google Chrome"));
    assert!(is_automation_title("MAGABRO (@ada) / X - Google Chrome"));
    assert!(is_automation_title("x.com/ada - Google Chrome"));
    assert!(!is_automation_title("New Tab - Google Chrome"));
    assert!(!is_automation_title(
        "Kalshi - Prediction Market - Google Chrome"
    ));
    assert!(!is_automation_title("Billing - Google Chrome"));
}

#[test]
fn cmd_quoting_keeps_percent_encoded_compose_urls() {
    let url = crate::publish::quote_composer_url("2118971448614334959");
    assert!(!url.contains('%'), "{url}");
    assert!(
        url.contains("url=https://x.com/i/status/2118971448614334959"),
        "{url}"
    );
    let line = super::cmd_c_argument(
        std::path::Path::new("opencli.cmd"),
        &["browser".into(), "open".into(), url],
    );
    assert!(
        line.contains("url=https://x.com/i/status/2118971448614334959"),
        "{line}"
    );
    assert!(!line.contains('%'), "{line}");
}

#[test]
#[cfg(windows)]
fn resolver_finds_cmd_and_ps1_shims_on_a_path() {
    let dir = tempfile::tempdir().unwrap();
    let cmd = dir.path().join("shim.cmd");
    let ps1 = dir.path().join("tool.ps1");
    std::fs::write(&cmd, "@echo off\r\n").unwrap();
    std::fs::write(&ps1, "Write-Output ok\r\n").unwrap();
    let path = std::ffi::OsString::from(dir.path());
    let resolved_cmd = resolve_with_path("shim", Some(path.as_os_str())).expect("cmd shim");
    assert_eq!(resolved_cmd.kind, ProgramKind::Cmd);
    assert!(
        resolved_cmd
            .path
            .to_string_lossy()
            .eq_ignore_ascii_case(&cmd.to_string_lossy())
    );
    let resolved_ps1 = resolve_with_path("tool", Some(path.as_os_str())).expect("ps1 shim");
    assert_eq!(resolved_ps1.kind, ProgramKind::PowerShell);
    assert!(
        resolved_ps1
            .path
            .to_string_lossy()
            .eq_ignore_ascii_case(&ps1.to_string_lossy())
    );
    assert!(resolve_with_path("missing-tool", Some(path.as_os_str())).is_none());
}

#[test]
#[cfg(windows)]
fn windows_shims_run_without_a_console() {
    let dir = tempfile::tempdir().unwrap();
    let cmd = dir.path().join("echo-shim.cmd");
    std::fs::write(&cmd, "@echo off\r\necho shim-ok\r\n").unwrap();
    let output = SystemRunner
        .run(cmd.to_str().unwrap(), &[])
        .expect("cmd shim runs");
    assert!(output.stdout.contains("shim-ok"), "{}", output.stdout);

    let ps1 = dir.path().join("echo-shim.ps1");
    std::fs::write(&ps1, "Write-Output ps1-ok\r\nWrite-Output $args[0]\r\n").unwrap();
    let output = SystemRunner
        .run(ps1.to_str().unwrap(), &["ps1-arg".into()])
        .expect("ps1 shim runs");
    assert!(output.stdout.contains("ps1-ok"), "{output:?}");
    assert!(output.stdout.contains("ps1-arg"), "{output:?}");
}

#[cfg(windows)]
#[test]
fn windows_prefers_cmd_shim_over_extensionless_shell_script() {
    let dir = tempfile::tempdir().unwrap();
    let bare = dir.path().join("opencli");
    let cmd = dir.path().join("opencli.cmd");
    std::fs::write(&bare, "#!/bin/sh\necho shell\n").unwrap();
    std::fs::write(&cmd, "@echo off\r\n").unwrap();
    let path = std::ffi::OsString::from(dir.path());
    let resolved = resolve_with_path("opencli", Some(path.as_os_str())).expect("cmd shim");
    assert_eq!(resolved.kind, ProgramKind::Cmd);
    assert!(
        resolved
            .path
            .to_string_lossy()
            .eq_ignore_ascii_case(&cmd.to_string_lossy())
    );
}

#[cfg(windows)]
#[test]
fn cmd_shim_receives_arguments_including_spaces() {
    let dir = tempfile::tempdir().unwrap();
    let nested = dir.path().join("dir with space");
    std::fs::create_dir(&nested).unwrap();
    let cmd = nested.join("echo-shim.cmd");
    std::fs::write(&cmd, "@echo off\r\necho [%~1]\r\n").unwrap();
    let output = SystemRunner
        .run(cmd.to_str().unwrap(), &["hello world".into()])
        .expect("cmd shim forwards args");
    assert!(
        output.stdout.contains("[hello world]"),
        "status {} stdout {:?} stderr {:?}",
        output.status,
        output.stdout,
        output.stderr
    );
}

#[cfg(windows)]
#[test]
fn npm_cmd_shim_unwraps_node_entrypoint_and_preserves_newlines() {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir
        .path()
        .join("node_modules")
        .join("@jackwener")
        .join("opencli")
        .join("dist")
        .join("src");
    std::fs::create_dir_all(&entry).unwrap();
    let main_js = entry.join("main.js");
    std::fs::write(
        &main_js,
        "console.log(JSON.stringify(process.argv.slice(2)));\n",
    )
    .unwrap();
    let cmd = dir.path().join("opencli.cmd");
    std::fs::write(
        &cmd,
        "@ECHO off\r\n\"%_prog%\"  \"%dp0%\\node_modules\\@jackwener\\opencli\\dist\\src\\main.js\" %*\r\n",
    )
    .unwrap();
    let fake_node = dir.path().join("node.exe");
    std::fs::write(&fake_node, b"MZ").unwrap();

    let (resolved_node, resolved_script) =
        super::unwrap_npm_node_shim(&cmd, &["%dp0%\\", "%dp0%/", "%~dp0\\", "%~dp0/", "%~dp0"])
            .expect("npm shim should unwrap to node.exe + main.js");
    assert_eq!(resolved_node, fake_node);
    assert_eq!(resolved_script, main_js);

    // Remove dummy node.exe so PATH `node` runs if installed on this machine.
    std::fs::remove_file(&fake_node).unwrap();
    if resolve_program("node").is_some() {
        let body = "Line 1 hook.\n\nLine 2 detail.\nLine 3 CTA";
        let output = SystemRunner
            .run(
                cmd.to_str().unwrap(),
                &[
                    "twitter".into(),
                    "post".into(),
                    body.into(),
                    "--window".into(),
                    "background".into(),
                ],
            )
            .expect("unwrapped npm shim runs with real node");
        assert_eq!(output.status, 0);
        let parsed: Vec<String> = serde_json::from_str(output.stdout.trim()).unwrap();
        assert_eq!(
            parsed,
            vec!["twitter", "post", body, "--window", "background"]
        );
    }
}

#[test]
#[cfg(unix)]
fn exited_child_with_pipe_holding_grandchild_does_not_hang() {
    // `sh` exits at once; the backgrounded sleep inherits stdout
    // and holds the pipe open 30s. The old join-the-readers code
    // blocked for all 30s (or forever for a daemon); the bounded
    // drain must return quickly, keeping already-written output.
    use super::output_with_timeout;
    use std::process::Command;
    use std::time::Duration;
    let mut command = Command::new("sh");
    command.args(["-c", "echo early-marker; (sleep 30 &)"]);
    let started = std::time::Instant::now();
    let output = output_with_timeout(command, Duration::from_secs(60)).expect("runs");
    assert_eq!(output.status, 0);
    assert!(output.stdout.contains("early-marker"), "{output:?}");
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "drain took {:?}",
        started.elapsed()
    );
}
