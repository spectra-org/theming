//! Reloads (port `Runner`): a signal to this user's processes of one app, or
//! a command; the zen-web target's compiler as a filter; the dconf target's
//! `dconf read|write|reset` (`engine/dconf.rs`). Never anything written into
//! a terminal (116 rule 1).

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use spectra_theming_core::targets::{Reload, Signal};

pub trait Runner: Sync {
    /// Sends `signal` to this user's processes named one of `comm`; how many.
    fn signal(&self, comm: &[String], signal: Signal) -> usize;
    fn command(&self, argv: &[String]) -> Result<(), String>;
    /// Runs `argv` with `input` on stdin; its stdout (the zen-web target's
    /// LESS compiler, `dconf read`).
    fn filter(&self, argv: &[String], input: &str) -> Result<String, String>;
}

/// Runs `reload` for the target file at `path`.
pub fn run(r: &dyn Runner, reload: &Reload, path: &Path) -> Result<(), String> {
    match reload {
        Reload::None => Ok(()),
        Reload::Signal { comm, signal } => {
            r.signal(comm, *signal);
            Ok(())
        }
        Reload::Command(argv) => {
            let file = path.to_string_lossy();
            let argv: Vec<String> = argv.iter().map(|a| a.replace("{file}", &file)).collect();
            r.command(&argv)
        }
    }
}

/// The real thing: `/proc` and `kill(2)`, `std::process`.
pub struct System;

const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);

impl Runner for System {
    fn signal(&self, comm: &[String], signal: Signal) -> usize {
        use std::os::unix::fs::MetadataExt;
        let me = rustix::process::getuid().as_raw();
        let own = std::process::id();
        let sig = match signal {
            Signal::Usr1 => rustix::process::Signal::USR1,
            Signal::Usr2 => rustix::process::Signal::USR2,
        };
        let Ok(rd) = std::fs::read_dir("/proc") else {
            return 0;
        };
        let mut n = 0;
        for e in rd.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<i32>().ok()) else {
                continue;
            };
            if pid as u32 == own || e.metadata().map(|m| m.uid()).ok() != Some(me) {
                continue;
            }
            // Only the process name: nothing else of other processes is read.
            let Ok(name) = std::fs::read_to_string(e.path().join("comm")) else {
                continue;
            };
            if !comm.iter().any(|c| c == name.trim_end()) {
                continue;
            }
            if let Some(p) = rustix::process::Pid::from_raw(pid)
                && rustix::process::kill_process(p, sig).is_ok()
            {
                n += 1;
            }
        }
        n
    }

    fn command(&self, argv: &[String]) -> Result<(), String> {
        let (prog, args) = argv.split_first().ok_or("empty command")?;
        let mut child = Command::new(prog)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{prog}: {e}"))?;
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(s)) if s.success() => return Ok(()),
                Ok(Some(s)) => return Err(format!("{prog}: {s}")),
                Ok(None) if start.elapsed() > COMMAND_TIMEOUT => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{prog}: no answer in 5 s"));
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(e) => return Err(format!("{prog}: {e}")),
            }
        }
    }

    fn filter(&self, argv: &[String], input: &str) -> Result<String, String> {
        use std::io::{Read, Write};
        let (prog, args) = argv.split_first().ok_or("empty command")?;
        let mut child = Command::new(prog)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{prog}: {e}"))?;
        // Read both pipes on threads, so a big output never blocks the write.
        let mut stdout = child.stdout.take().ok_or("no stdout")?;
        let mut stderr = child.stderr.take().ok_or("no stderr")?;
        let out = std::thread::spawn(move || {
            let mut s = String::new();
            stdout.read_to_string(&mut s).map(|_| s)
        });
        let err = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = stderr.read_to_string(&mut s);
            s
        });
        let mut stdin = child.stdin.take().ok_or("no stdin")?;
        let wrote = stdin.write_all(input.as_bytes());
        drop(stdin);
        let start = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(s)) => break s,
                Ok(None) if start.elapsed() > FILTER_TIMEOUT => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{prog}: no answer in 30 s"));
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(e) => return Err(format!("{prog}: {e}")),
            }
        };
        let out = out.join().map_err(|_| "reader failed")?;
        let err = err.join().unwrap_or_default();
        if !status.success() {
            return Err(format!("{prog}: {status}: {}", err.trim()));
        }
        wrote.map_err(|e| format!("{prog}: {e}"))?;
        out.map_err(|e| format!("{prog}: {e}"))
    }
}

const FILTER_TIMEOUT: Duration = Duration::from_secs(30);
