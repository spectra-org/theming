//! Hyprland keeps the colours `hyprctl eval` gave it in its running config
//! only: a config reload (yours, a switch, its file watcher) puts your
//! config's values back. Listening on its event socket and evaluating the
//! file again at `configreloaded` (and when Hyprland is first reached) makes
//! a line in your hyprland.lua unnecessary. Read-only: nothing is sent on
//! the socket.

use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use spectra_theming_core::paths::{Env, set};

const RETRY: Duration = Duration::from_secs(2);

/// `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock`.
pub fn socket(env: Env) -> Option<PathBuf> {
    let run = PathBuf::from(set(env, "XDG_RUNTIME_DIR")?);
    let sig = set(env, "HYPRLAND_INSTANCE_SIGNATURE")?;
    Some(run.join("hypr").join(sig).join(".socket2.sock"))
}

/// A flag set on every (re)connect and every `configreloaded`; the serve
/// loop takes it and re-applies the hyprland target.
pub fn watch(socket: PathBuf) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    std::thread::spawn(move || {
        loop {
            if let Ok(s) = UnixStream::connect(&socket) {
                f.store(true, Ordering::SeqCst);
                for line in BufReader::new(s).lines() {
                    let Ok(line) = line else { break };
                    if line.starts_with("configreloaded>>") {
                        f.store(true, Ordering::SeqCst);
                    }
                }
            }
            std::thread::sleep(RETRY);
        }
    });
    flag
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::unix::net::UnixListener;

    #[test]
    fn the_socket_path() {
        let e = |k: &str| match k {
            "XDG_RUNTIME_DIR" => Some("/run/user/1".into()),
            "HYPRLAND_INSTANCE_SIGNATURE" => Some("abc".into()),
            _ => None,
        };
        assert_eq!(
            socket(&e),
            Some(PathBuf::from("/run/user/1/hypr/abc/.socket2.sock"))
        );
        assert_eq!(socket(&|_: &str| None), None);
    }

    #[test]
    fn flags_a_connect_and_each_config_reload() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("s");
        let l = UnixListener::bind(&path).unwrap();
        let flag = watch(path);
        let (mut conn, _) = l.accept().unwrap();
        let wait = |want: bool| {
            for _ in 0..200 {
                if flag.swap(false, Ordering::SeqCst) == want {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            false
        };
        assert!(wait(true), "connected");
        conn.write_all(b"workspace>>2\nactivewindow>>a,b\n")
            .unwrap();
        std::thread::sleep(Duration::from_millis(50));
        assert!(!flag.load(Ordering::SeqCst), "other events: nothing");
        conn.write_all(b"configreloaded>>\n").unwrap();
        assert!(wait(true), "a config reload");
    }
}
