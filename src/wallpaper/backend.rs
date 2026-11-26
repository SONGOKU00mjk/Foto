// SPDX-License-Identifier: GPL-3.0-only
//! Wallpaper application backends.
//!
//! foto never paints the wallpaper itself in v1: it asks a backend (wally,
//! swaybg, awww or a user command) to do it. Commands are argv arrays, never
//! shell strings, so paths with spaces or quotes are safe.

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::config::{BackendKind, Config, FillMode, Transition, WallpaperConfig};

#[derive(Debug, thiserror::Error)]
pub enum WallpaperError {
    #[error("{0}")]
    Message(String),
    #[error("wallpaper backend '{0}' is not installed")]
    Missing(String),
    #[error("image is not readable: {0}")]
    Image(String),
    #[error("cannot start backend: {0}")]
    Io(#[from] std::io::Error),
}

pub fn apply(config: &Config, path: &Path, output: Option<&str>) -> Result<(), WallpaperError> {
    let wallpaper = &config.wallpaper;
    if !path.is_file() {
        return Err(WallpaperError::Message(format!(
            "no such image: {}",
            path.display()
        )));
    }
    if image::ImageReader::open(path)
        .map_err(|err| WallpaperError::Image(err.to_string()))?
        .with_guessed_format()
        .map_err(|err| WallpaperError::Image(err.to_string()))?
        .into_dimensions()
        .is_err()
    {
        return Err(WallpaperError::Image(format!(
            "unsupported or corrupt image: {}",
            path.display()
        )));
    }

    if wallpaper.backend == BackendKind::Native {
        return apply_native(path, output, wallpaper);
    }

    if let Some(shell) = &wallpaper.shell_command {
        return spawn_shell(shell, path, output);
    }

    let daemon = if wallpaper.backend == BackendKind::Wally {
        wally_daemon_running()
    } else {
        false
    };
    let argv = build_argv(wallpaper, path, output, daemon)?;
    if argv.is_empty() {
        return Err(WallpaperError::Message("empty backend command".into()));
    }
    let program = &argv[0];
    if crate::config::which(program).is_none() {
        return Err(WallpaperError::Missing(program.clone()));
    }
    if wallpaper.backend == BackendKind::Swaybg {
        let _ = Command::new("pkill")
            .arg("-x")
            .arg("swaybg")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    spawn_detached(&argv)
}

pub fn build_argv(
    wallpaper: &WallpaperConfig,
    path: &Path,
    output: Option<&str>,
    wally_daemon: bool,
) -> Result<Vec<String>, WallpaperError> {
    let path_string = path.to_string_lossy().to_string();
    let mut argv: Vec<String> = Vec::new();
    match wallpaper.backend {
        BackendKind::Wally => {
            if wally_daemon {
                argv.extend(["wally".to_string(), "set".to_string()]);
                if let Some(output) = output {
                    argv.push("-o".to_string());
                    argv.push(output.to_string());
                }
                argv.push("-i".to_string());
                argv.push(path_string);
            } else {
                argv.extend(["wally".to_string()]);
                if wallpaper.wally.replace {
                    argv.push("--replace".to_string());
                }
                argv.extend([
                    "-m".to_string(),
                    fill_mode(wallpaper.wally.mode).to_string(),
                    "--transition".to_string(),
                    transition(wallpaper.wally.transition).to_string(),
                    "--duration".to_string(),
                    wallpaper.wally.duration.to_string(),
                ]);
                if let Some(output) = output {
                    argv.push("-o".to_string());
                    argv.push(output.to_string());
                }
                argv.push("-i".to_string());
                argv.push(path_string);
            }
        }
        BackendKind::Swaybg => {
            argv.extend([
                "swaybg".to_string(),
                "-m".to_string(),
                fill_mode(wallpaper.wally.mode).to_string(),
                "-i".to_string(),
            ]);
            argv.push(path_string);
        }
        BackendKind::Awww => {
            argv.extend(["awww".to_string(), "img".to_string()]);
            argv.push(path_string);
            argv.extend([
                "--transition-type".to_string(),
                transition(wallpaper.wally.transition).to_string(),
            ]);
        }
        BackendKind::Native => {
            return Err(WallpaperError::Message(
                "the native backend is driven by foto wall-daemon".into(),
            ));
        }
        BackendKind::Command => {
            if wallpaper.command.is_empty() {
                return Err(WallpaperError::Message(
                    "backend 'command' has no command".into(),
                ));
            }
            if !wallpaper.command.iter().any(|arg| arg.contains("{}")) {
                return Err(WallpaperError::Message(
                    "backend command needs a {} placeholder".into(),
                ));
            }
            for arg in &wallpaper.command {
                argv.push(arg.replace("{}", &path_string));
            }
        }
    }
    if wallpaper.backend == BackendKind::Swaybg
        && let Some(output) = output
    {
        argv.push("-o".to_string());
        argv.push(output.to_string());
    }
    Ok(argv)
}

fn fill_mode(mode: FillMode) -> &'static str {
    match mode {
        FillMode::Fill => "fill",
        FillMode::Fit => "fit",
        FillMode::Stretch => "stretch",
        FillMode::Center => "center",
        FillMode::Tile => "tile",
    }
}

fn transition(transition: Transition) -> &'static str {
    match transition {
        Transition::Fade => "fade",
        Transition::Wipe => "wipe",
    }
}

fn spawn_detached(argv: &[String]) -> Result<(), WallpaperError> {
    let mut command = Command::new(&argv[0]);
    command.args(&argv[1..]);
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    let log = crate::xdg::cache_dir().join("wallpaper.log");
    let _ = crate::xdg::ensure_dir(&crate::xdg::cache_dir());
    if let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
    {
        let _ = command.stderr(Stdio::from(file));
    } else {
        command.stderr(Stdio::null());
    }
    // Detach from foto's session so the wallpaper survives after we exit.
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    command.spawn()?;
    Ok(())
}

fn spawn_shell(shell: &str, path: &Path, output: Option<&str>) -> Result<(), WallpaperError> {
    let mut command = Command::new("sh");
    command.arg("-c").arg(shell);
    command.env("FOTO_WALLPAPER", path);
    if let Some(output) = output {
        command.env("FOTO_OUTPUT", output);
    }
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    command.spawn()?;
    Ok(())
}

fn apply_native(
    path: &Path,
    output: Option<&str>,
    wallpaper: &WallpaperConfig,
) -> Result<(), WallpaperError> {
    let socket = crate::wallpaper::daemon::socket_path();
    if UnixStream::connect(&socket).is_err() {
        spawn_native_daemon()?;
        wait_for_socket(&socket)?;
    }
    let mut stream = UnixStream::connect(&socket).map_err(|err| {
        WallpaperError::Message(format!(
            "foto wall-daemon is not reachable at {}: {err}",
            socket.display()
        ))
    })?;
    let command = serde_json::json!({
        "action": "set",
        "path": path,
        "mode": fill_mode(wallpaper.wally.mode),
        "output": output,
    });
    stream
        .write_all(format!("{command}\n").as_bytes())
        .map_err(|err| {
            WallpaperError::Message(format!("cannot talk to foto wall-daemon: {err}"))
        })?;
    Ok(())
}

fn spawn_native_daemon() -> Result<(), WallpaperError> {
    let exe = std::env::current_exe()
        .map_err(|err| WallpaperError::Message(format!("cannot locate foto: {err}")))?;
    let mut command = Command::new(exe);
    command.arg("wall-daemon");
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    command
        .spawn()
        .map_err(|err| WallpaperError::Message(format!("cannot start foto wall-daemon: {err}")))?;
    Ok(())
}

fn wait_for_socket(socket: &Path) -> Result<(), WallpaperError> {
    let deadline = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < deadline {
        if UnixStream::connect(socket).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Err(WallpaperError::Message(format!(
        "foto wall-daemon did not start (socket {})",
        socket.display()
    )))
}

pub fn native_daemon_running() -> bool {
    UnixStream::connect(crate::wallpaper::daemon::socket_path()).is_ok()
}

fn wally_socket_path() -> Option<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("/run/user/{}", unsafe { libc::getuid() })));
    let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".to_string());
    Some(runtime.join(format!("wally-{display}.sock")))
}

pub fn wally_daemon_running() -> bool {
    wally_socket_path()
        .map(|socket| UnixStream::connect(socket).is_ok())
        .unwrap_or(false)
}

/// Current wallpapers reported by the backend, if it can answer.
pub fn current(wallpaper: &WallpaperConfig) -> Vec<(String, PathBuf)> {
    if wallpaper.backend == BackendKind::Native {
        return crate::state::WallpaperState::load()
            .path
            .map(|path| vec![("native".to_string(), PathBuf::from(path))])
            .unwrap_or_default();
    }
    if wallpaper.backend != BackendKind::Wally {
        return Vec::new();
    }
    let Ok(output) = Command::new("wally").arg("--query").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let mut parts = line.split_whitespace();
            let name = parts.next()?.to_string();
            let path = parts.last()?;
            if !path.contains('/') {
                return None;
            }
            Some((name, PathBuf::from(path)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WallyConfig;

    fn wallpaper(backend: BackendKind) -> WallpaperConfig {
        WallpaperConfig {
            backend,
            command: vec!["wally".into(), "-i".into(), "{}".into()],
            ..WallpaperConfig::default()
        }
    }

    #[test]
    fn wally_argv_uses_replace_and_fade() {
        let args = build_argv(
            &wallpaper(BackendKind::Wally),
            Path::new("/tmp/a b.jpg"),
            None,
            false,
        )
        .unwrap();
        assert_eq!(args[0], "wally");
        assert!(args.contains(&"--replace".to_string()));
        assert!(args.contains(&"/tmp/a b.jpg".to_string()));
        assert!(args.contains(&"fade".to_string()));
    }

    #[test]
    fn wally_daemon_uses_set() {
        let args = build_argv(
            &wallpaper(BackendKind::Wally),
            Path::new("/tmp/a.jpg"),
            None,
            true,
        )
        .unwrap();
        assert_eq!(args, vec!["wally", "set", "-i", "/tmp/a.jpg"]);
    }

    #[test]
    fn wally_daemon_output_comes_before_input() {
        let args = build_argv(
            &wallpaper(BackendKind::Wally),
            Path::new("/tmp/a b.jpg"),
            Some("DP-1"),
            true,
        )
        .unwrap();
        assert_eq!(
            args,
            vec!["wally", "set", "-o", "DP-1", "-i", "/tmp/a b.jpg"]
        );
    }

    #[test]
    fn output_flag_is_added_for_wally_and_swaybg() {
        let args = build_argv(
            &wallpaper(BackendKind::Swaybg),
            Path::new("/tmp/a.jpg"),
            Some("DP-1"),
            false,
        )
        .unwrap();
        assert!(args.windows(2).any(|w| w == ["-o", "DP-1"]));
    }

    #[test]
    fn command_backend_substitutes_placeholder() {
        let args = build_argv(
            &wallpaper(BackendKind::Command),
            Path::new("/tmp/a b.jpg"),
            None,
            false,
        )
        .unwrap();
        assert_eq!(args, vec!["wally", "-i", "/tmp/a b.jpg"]);
    }

    #[test]
    fn command_without_placeholder_is_rejected() {
        let mut config = wallpaper(BackendKind::Command);
        config.command = vec!["wally".into(), "-i".into()];
        assert!(build_argv(&config, Path::new("/tmp/a.jpg"), None, false).is_err());
    }

    #[test]
    fn wally_defaults_match_config() {
        let wally = WallyConfig::default();
        assert_eq!(wally.duration, 300);
    }
}
