//! Where Mado keeps its files: one folder, `~/.alkaline/mado`, in the
//! studio's folder, which `MADO_HOME` overrides (the tests and a probe
//! copy use it, so neither touches the person's own). A `~/.mado` from
//! before is moved there whole at the first launch.
//!
//! Every write is a temp file and a rename, so a reader sees the old file
//! or the new one and never half of one.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

/// The studio's folder in the home folder, where each of its apps keeps
/// a folder of its own.
pub fn studio() -> PathBuf {
    home().join(".alkaline")
}

/// The data folder. `MADO_HOME` overrides (tests and probes use it).
/// It is `~/.alkaline/mado`; a folder from before the move, `~/.mado`,
/// is moved there whole at the first launch with no other copy running (`settle`, `other_copy_running`).
pub fn root() -> PathBuf {
    if let Some(p) = std::env::var_os("MADO_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let (new, old) = (studio().join("mado"), vec![home().join(".mado")]);
        // Another copy is looked for only when there is a folder to move:
        // `pgrep` takes about 40 ms, on the main thread at launch.
        if !new.exists() {
            if let Some(from) = old.iter().find(|p| p.is_dir()) {
                if other_copy_running() {
                    return from.clone();
                }
            }
        }
        settle(&new, &old)
    })
    .clone()
}

/// Whether a copy of Mado other than this process runs now: the
/// installed app beside a dev build, or the one a new launch is about to
/// end. It works in the folder from before and opens its files there by
/// name, so the move waits for a launch with none, and this run uses the
/// folder from before too: moved under it, that copy would make an empty
/// folder at the old place and write there. A Mac's `pgrep` leaves out
/// its own ancestors unless asked (`-a`, which on Linux means something
/// else). Off Unix none is known.
fn other_copy_running() -> bool {
    if !cfg!(unix) {
        return false;
    }
    let args: &[&str] = if cfg!(target_os = "macos") { &["-a", "-i", "-x", "Mado"] } else { &["-i", "-x", "Mado"] };
    let Ok(out) = crate::process::command("pgrep").args(args).output() else { return false };
    let own = std::process::id();
    String::from_utf8_lossy(&out.stdout).lines().filter_map(|l| l.split_whitespace().next()?.parse::<u32>().ok()).any(|pid| pid != own)
}

/// Where the data is: `new`, moved there from the first of `old` that is
/// a folder when `new` is not there yet. The move is a rename, whole, so
/// the data is never half in each; nothing is copied. A move that fails
/// leaves the data where it was and that folder is used, so nothing goes
/// missing; another copy of the app that moved it first is no failure.
pub fn settle(new: &Path, old: &[PathBuf]) -> PathBuf {
    if new.exists() {
        return new.to_path_buf();
    }
    let Some(from) = old.iter().find(|p| p.is_dir()) else {
        return new.to_path_buf();
    };
    if let Some(parent) = new.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match fs::rename(from, new) {
        Ok(()) => new.to_path_buf(),
        Err(_) if new.exists() => new.to_path_buf(),
        Err(_) => from.clone(),
    }
}

pub fn config_file() -> PathBuf {
    root().join("config.json")
}

/// What the window and the core remember between launches.
pub fn state_dir() -> PathBuf {
    root().join("state")
}

/// What can be thrown away and fetched again: downloads.
pub fn cache_dir() -> PathBuf {
    root().join("cache")
}

pub fn ensure_dirs() -> std::io::Result<()> {
    for dir in [root(), state_dir(), cache_dir()] {
        fs::create_dir_all(dir)?;
    }
    Ok(())
}

pub fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// What a file of settings or of state holds, written by this version or
/// another. A value this one cannot take is left at its default by itself:
/// with the whole file dropped for one, an update that changes the shape of
/// a value would put back everything else a person has chosen.
pub fn read_as<T: serde::Serialize + serde::de::DeserializeOwned + Default>(path: &Path) -> T {
    read_json(path).map(taken).unwrap_or_default()
}

fn taken<T: serde::Serialize + serde::de::DeserializeOwned + Default>(v: Value) -> T {
    if let Ok(whole) = serde_json::from_value(v.clone()) {
        return whole;
    }
    // Each value of `from` put into `all` at `at`, whole where it can be
    // read, else what is in it one by one.
    fn lay(all: &mut Value, at: &str, from: &Value, reads: &dyn Fn(&Value) -> bool) {
        let Value::Object(from) = from else { return };
        for (key, value) in from {
            let Some(Value::Object(here)) = all.pointer_mut(at) else { return };
            let was = here.insert(key.clone(), value.clone());
            if reads(all) {
                continue;
            }
            let Some(Value::Object(here)) = all.pointer_mut(at) else { return };
            match was {
                Some(was) => here.insert(key.clone(), was),
                None => here.remove(key),
            };
            lay(all, &format!("{at}/{}", key.replace('~', "~0").replace('/', "~1")), value, reads);
        }
    }
    let Ok(mut all) = serde_json::to_value(T::default()) else { return T::default() };
    lay(&mut all, "", &v, &|v| serde_json::from_value::<T>(v.clone()).is_ok());
    serde_json::from_value(all).unwrap_or_default()
}

pub fn write_json(path: &Path, data: &Value) -> std::io::Result<()> {
    let mut text = serde_json::to_string_pretty(data)?;
    text.push('\n');
    write_atomic(path, text.as_bytes())
}

/// Write through a sibling temp file and a rename.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let tmp = path.with_file_name(format!("{name}.tmp{}", std::process::id()));
    let result = (|| {
        let mut fh = fs::File::create(&tmp)?;
        fh.write_all(bytes)?;
        fh.sync_all().ok();
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
