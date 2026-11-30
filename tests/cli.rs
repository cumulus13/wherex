//! End-to-end tests for the `wherex` binary.

use std::io::Write;
#[cfg(unix)]
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_wherex"))
}

/// A command that exists on every supported platform.
fn common_cmd() -> &'static str {
    if cfg!(windows) {
        "cmd"
    } else {
        "sh"
    }
}

fn stdout_of(cmd: &mut Command) -> (String, i32) {
    let out = cmd.output().expect("run wherex");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn finds_a_common_command() {
    let (out, code) = stdout_of(bin().arg(common_cmd()));
    assert_eq!(code, 0);
    assert!(!out.trim().is_empty());
    // Piped => plain output: no ANSI escapes, no emoji.
    assert!(!out.contains('\x1b'));
    assert!(!out.contains('✅'));
}

#[test]
fn missing_command_exits_one() {
    let (out, code) = stdout_of(bin().arg("definitely-not-a-real-command-xyz"));
    assert_eq!(code, 1);
    assert!(out.is_empty());
}

#[test]
fn reads_names_from_stdin() {
    let mut child = bin()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("{}\n", common_cmd()).as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(!out.stdout.is_empty());
}

#[test]
fn json_is_valid() {
    let (out, code) = stdout_of(bin().args(["--json", common_cmd()]));
    assert_eq!(code, 0);
    let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
    assert_eq!(v[0]["found"], true);
    assert_eq!(v[0]["matches"][0]["active"], true);
}

#[test]
fn null_separated_output() {
    let out = bin().args(["-0", common_cmd()]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout.last(), Some(&0u8));
}

#[test]
fn color_always_forces_decorations() {
    let (out, _) = stdout_of(bin().args(["--color", "always", common_cmd()]));
    assert!(out.contains('\x1b'));
}

#[test]
fn doctor_runs() {
    let (out, _) = stdout_of(bin().arg("--doctor"));
    assert!(out.contains("PATH doctor"));
}

#[test]
fn completions_generate() {
    let (out, code) = stdout_of(bin().args(["--completions", "bash"]));
    assert_eq!(code, 0);
    assert!(out.contains("wherex"));
}

#[cfg(unix)]
mod unix_only {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    fn sandbox(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("wherex-test-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, body).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn shadowing_and_first_flag() {
        let a = sandbox("a");
        let b = sandbox("b");
        let pa = script(&a, "demo-tool", "#!/bin/sh\necho a\n");
        let pb = script(&b, "demo-tool", "#!/bin/sh\necho b\n");
        let path = format!("{}:{}", a.display(), b.display());

        let (out, code) = stdout_of(bin().args(["--path", &path, "demo-tool"]));
        assert_eq!(code, 0);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines, vec![pa.to_str().unwrap(), pb.to_str().unwrap()]);

        let (out, _) = stdout_of(bin().args(["--path", &path, "-1", "demo-tool"]));
        assert_eq!(out.trim(), pa.to_str().unwrap());

        let _ = fs::remove_dir_all(a);
        let _ = fs::remove_dir_all(b);
    }

    #[test]
    fn glob_and_non_executables() {
        let d = sandbox("glob");
        script(&d, "tool-one", "#!/bin/sh\n");
        script(&d, "tool-two", "#!/bin/sh\n");
        fs::write(d.join("tool-notexec"), "data").unwrap();
        let (out, _) = stdout_of(bin().args(["--path", d.to_str().unwrap(), "tool-*"]));
        assert_eq!(out.lines().count(), 2);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn preview_shows_line_numbers_and_content() {
        let d = sandbox("preview");
        script(&d, "hello", "#!/bin/sh\necho hello-preview\n");
        let (out, code) = stdout_of(bin().args([
            "--path",
            d.to_str().unwrap(),
            "--color",
            "always",
            "-p",
            "hello",
        ]));
        assert_eq!(code, 0);
        assert!(out.contains("File:"));
        assert!(out.contains("hello"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn suggests_similar_names() {
        let d = sandbox("suggest");
        script(&d, "mytool", "#!/bin/sh\n");
        let out = bin()
            .args(["--path", d.to_str().unwrap(), "mytoal"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&out.stderr).contains("mytool"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn doctor_detects_duplicates_and_missing() {
        let d = sandbox("doctor");
        let path = format!("{}:{}:/nonexistent-wherex-dir", d.display(), d.display());
        let (out, code) = stdout_of(bin().args(["--path", &path, "--doctor"]));
        assert_eq!(code, 1);
        assert!(out.contains("duplicate of #1"));
        assert!(out.contains("does not exist"));
        let _ = fs::remove_dir_all(d);
    }
}
