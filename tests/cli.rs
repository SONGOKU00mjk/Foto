// SPDX-License-Identifier: GPL-3.0-only
//! CLI-level tests that exercise the built binary without Wayland.

use std::io::Write;
use std::process::{Command, Stdio};

const CONFIG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/config.example.kdl");

fn foto() -> Command {
    Command::new(env!("CARGO_BIN_EXE_foto"))
}

#[test]
fn check_config_accepts_the_example() {
    let output = foto()
        .args(["--config", CONFIG, "--check-config"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("config ok"), "{stdout}");
}

#[test]
fn check_config_reports_a_span_and_exits_one() {
    let path = std::env::temp_dir().join(format!("foto-bad-{}.kdl", std::process::id()));
    std::fs::write(&path, "window {\n  widht 640\n}\n").unwrap();
    let output = foto()
        .args(["--config", path.to_str().unwrap(), "--check-config"])
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown key 'widht'"), "{stderr}");
    assert!(stderr.contains(":2:"), "{stderr}");
}

#[test]
fn config_print_emits_kdl() {
    let output = foto()
        .args(["--config", CONFIG, "config", "print"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("config-version 1"));
    assert!(stdout.contains("wallpaper {"));
    assert!(stdout.contains("theme \"tokyo-night\""));
}

#[test]
fn dmenu_with_no_stdin_exits_one() {
    let mut child = foto()
        .args(["--config", CONFIG, "--dmenu"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Close stdin immediately.
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn theme_commands_create_and_show_custom_themes() {
    let dir = std::env::temp_dir().join(format!("foto-theme-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("config.kdl");

    let list = foto()
        .args(["--config", config.to_str().unwrap(), "theme", "list"])
        .output()
        .unwrap();
    assert!(list.status.success());
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(stdout.contains("kanagawa"), "{stdout}");

    let new = foto()
        .args([
            "--config",
            config.to_str().unwrap(),
            "theme",
            "new",
            "ocean",
            "--base",
            "nord",
        ])
        .output()
        .unwrap();
    assert!(
        new.status.success(),
        "{}",
        String::from_utf8_lossy(&new.stderr)
    );
    let theme_path = dir.join("themes/ocean.kdl");
    let theme = std::fs::read_to_string(&theme_path).unwrap();
    assert!(theme.contains("base \"nord\""), "{theme}");

    let show = foto()
        .args([
            "--config",
            config.to_str().unwrap(),
            "theme",
            "show",
            "ocean",
        ])
        .output()
        .unwrap();
    assert!(show.status.success());
    assert!(String::from_utf8_lossy(&show.stdout).contains("colors {"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn config_init_writes_the_full_template_and_refuses_to_overwrite() {
    let dir = std::env::temp_dir().join(format!("foto-init-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.kdl");

    let first = foto()
        .args(["--config", path.to_str().unwrap(), "config", "init"])
        .output()
        .unwrap();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("effects {"));
    assert!(content.contains("selection-bar #true"));
    assert!(content.contains("dir \"~/Pictures/wallpapers\""));

    let second = foto()
        .args(["--config", path.to_str().unwrap(), "config", "init"])
        .output()
        .unwrap();
    assert_eq!(second.status.code(), Some(1));

    let forced = foto()
        .args([
            "--config",
            path.to_str().unwrap(),
            "config",
            "init",
            "--force",
        ])
        .output()
        .unwrap();
    assert!(forced.status.success());
    let backups = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().contains(".bak."))
        .count();
    assert_eq!(backups, 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn doctor_reports_environment() {
    let output = foto()
        .args(["--config", CONFIG, "doctor"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("foto doctor"), "{stdout}");
    assert!(stdout.contains("layer shell"), "{stdout}");
}

#[test]
fn empty_config_is_valid_and_defaults_apply() {
    let path = std::env::temp_dir().join(format!("foto-empty-{}.kdl", std::process::id()));
    std::fs::write(&path, "").unwrap();
    let mut child = foto()
        .args([
            "--config",
            path.to_str().unwrap(),
            "--dmenu",
            "--bench-startup",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let _ = stdin.write_all(b"alpha\nbeta\n");
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    let _ = std::fs::remove_file(&path);
    // Without Wayland the UI fails to start; either way it must not be a config error.
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("unknown key"), "{stderr}");
}
