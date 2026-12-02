//! Runs external processes off the UI thread and streams their output lines back.

use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Line(String),
    Exit(bool),
}

pub fn command(program: &Path) -> Command {
    let mut c = Command::new(program);
    c.env("PYTHONUTF8", "1").env("PYTHONIOENCODING", "utf-8");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

/// Starts `program args` and sends every stdout/stderr line, then `Exit`, tagged with `id`.
/// Returns the process id so the caller can kill it, or the spawn error.
pub fn spawn<T: Copy + Send + 'static>(
    id: T,
    program: &Path,
    args: &[String],
    tx: Sender<(T, Msg)>,
    wake: impl Fn() + Send + Sync + Clone + 'static,
) -> std::io::Result<u32> {
    let mut child = command(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let pid = child.id();
    let stdout = child.stdout.take().expect("piped");
    let stderr = child.stderr.take().expect("piped");
    std::thread::spawn(move || {
        let err_pump = {
            let (tx, wake) = (tx.clone(), wake.clone());
            std::thread::spawn(move || pump(id, stderr, &tx, &wake))
        };
        pump(id, stdout, &tx, &wake);
        let _ = err_pump.join();
        let ok = child.wait().map(|s| s.success()).unwrap_or(false);
        let _ = tx.send((id, Msg::Exit(ok)));
        wake();
    });
    Ok(pid)
}

fn pump<T: Copy>(id: T, r: impl Read, tx: &Sender<(T, Msg)>, wake: &impl Fn()) {
    let mut r = BufReader::new(r);
    let mut buf = Vec::new();
    while r.read_until(b'\n', &mut buf).is_ok_and(|n| n > 0) {
        let line = String::from_utf8_lossy(&buf).trim_end_matches(['\r', '\n']).to_string();
        buf.clear();
        if tx.send((id, Msg::Line(line))).is_err() {
            return;
        }
        wake();
    }
}

/// Kills the process and its children (yt-dlp spawns ffmpeg).
pub fn kill_tree(pid: u32) {
    #[cfg(windows)]
    let _ = command(Path::new("taskkill")).args(["/PID", &pid.to_string(), "/T", "/F"]).output();
    #[cfg(not(windows))]
    let _ = Command::new("kill").args(["-TERM", &format!("-{pid}"), &pid.to_string()]).output();
}

/// Output of a short command (versions, probes), or `None` if it couldn't run.
pub fn output(program: &Path, args: &[&str]) -> Option<std::process::Output> {
    command(program).args(args).stdin(Stdio::null()).output().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn streams_lines_then_exit() {
        let (tx, rx) = mpsc::channel();
        spawn(7u64, Path::new("cargo"), &["--version".into()], tx, || {}).unwrap();
        let mut got = Vec::new();
        while let Ok((id, m)) = rx.recv_timeout(Duration::from_secs(20)) {
            assert_eq!(id, 7);
            let end = m == Msg::Exit(true);
            got.push(m);
            if end {
                break;
            }
        }
        assert!(matches!(&got[0], Msg::Line(l) if l.starts_with("cargo ")));
        assert_eq!(got.last(), Some(&Msg::Exit(true)));
    }

    #[test]
    fn missing_program_is_an_error() {
        let (tx, _rx) = mpsc::channel::<(u8, Msg)>();
        assert!(spawn(0u8, Path::new("definitely-not-a-binary-xyz"), &[], tx, || {}).is_err());
    }
}
