//! Reading and writing the files that hold a presentation's ink, rehearsals and notes, so that what
//! could not be read is never written over.
//!
//! - A file that is there but cannot be read now (no permission, still in the cloud) stays as it is.
//!   What is added meanwhile goes into a copy beside it.
//! - A file that can be read but is damaged is set aside under another name before the first save.
//! - A save replaces the file in one step, so a crash never leaves half a file.
use std::collections::HashMap;
use std::io::{Error, ErrorKind, Result, Write};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, MutexGuard};

/// Why a file must not be written over.
#[derive(Clone, Debug, PartialEq)]
pub enum Kept {
    /// It could not be read. Later saves go into this one copy.
    OutOfReach { copy: Option<PathBuf> },
    /// It held these bytes, which make no sense.
    Damaged(Vec<u8>),
}

static KEPT: LazyLock<Mutex<HashMap<PathBuf, Kept>>> = LazyLock::new(Default::default);

fn all() -> MutexGuard<'static, HashMap<PathBuf, Kept>> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Reads a file. The error kind is `NotFound` only if there is no such file.
pub fn read(path: &Path) -> Result<Vec<u8>> {
    let r = match std::fs::read(path) {
        // iCloud can leave `.name.icloud` in the place of a file it has not downloaded.
        Err(e) if e.kind() == ErrorKind::NotFound && beside(path, |n| format!(".{n}.icloud")).exists() => Err(Error::other("it has not been downloaded yet")),
        r => r,
    };
    match &r {
        Err(e) if e.kind() != ErrorKind::NotFound => keep_unread(path),
        _ => drop(all().remove(path)),
    }
    r
}

/// Marks a file as one that could not be read.
pub fn keep_unread(path: &Path) {
    all().insert(path.to_path_buf(), Kept::OutOfReach { copy: None });
}

/// Marks a file that was read, but makes no sense.
pub fn keep_damaged(path: &Path, bytes: Vec<u8>) {
    all().insert(path.to_path_buf(), Kept::Damaged(bytes));
}

/// Why this file must not be written over, if so.
pub fn kept(path: &Path) -> Option<Kept> {
    all().get(path).cloned()
}

/// Saves `bytes`, never over something that could not be read. If they went into a copy instead, the
/// error says so.
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut all = all();
    let copy = match all.get(path) {
        None => return replace(path, bytes),
        Some(Kept::Damaged(was)) => match std::fs::read(path) {
            Ok(now) if now == *was => {
                std::fs::rename(path, numbered(path, "unreadable"))?;
                all.remove(path);
                return replace(path, bytes);
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                all.remove(path);
                return replace(path, bytes);
            }
            // It changed since, and may be whole now.
            _ => None,
        },
        Some(Kept::OutOfReach { copy }) => copy.clone(),
    };
    let copy = copy.unwrap_or_else(|| numbered(path, "copy"));
    replace(&copy, bytes)?;
    let name = copy.file_name().unwrap_or_default().to_string_lossy().to_string();
    all.insert(path.to_path_buf(), Kept::OutOfReach { copy: Some(copy) });
    Err(Error::other(format!("the file could not be read when it was opened, so it is left as it is. Your changes are in {name}.")))
}

fn beside(path: &Path, name: impl FnOnce(&str) -> String) -> PathBuf {
    path.with_file_name(name(&path.file_name().unwrap_or_default().to_string_lossy()))
}

/// A free name beside the file: `talk.texora.json` gives `talk.texora.copy-1700000000.json`.
fn numbered(path: &Path, word: &str) -> PathBuf {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = |n: u64| beside(path, |f| f.rsplit_once('.').map(|(stem, ext)| format!("{stem}.{word}-{n}.{ext}")).unwrap_or(format!("{f}.{word}-{n}")));
    (now..).map(name).find(|p| !p.exists()).unwrap()
}

/// Puts `bytes` in the file's place in one step.
fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    // A link stays a link; the file it leads to is replaced.
    let path = &path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let old = match std::fs::OpenOptions::new().write(true).open(path) {
        Ok(f) => Some(f.metadata()?.permissions()),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        // A locked file stays locked.
        Err(e) => return Err(e),
    };
    let tmp = beside(path, |n| format!(".{n}.saving-{}", std::process::id()));
    let Ok(mut f) = std::fs::File::create(&tmp) else {
        // A folder that takes no new files: the file itself can still be written.
        return std::fs::write(path, bytes);
    };
    let written = f.write_all(bytes).and_then(|_| f.sync_all());
    drop(f);
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if let Some(p) = old {
        let _ = std::fs::set_permissions(&tmp, p);
    }
    if std::fs::rename(&tmp, path).is_err() {
        // Another program holds the file open (Windows).
        let _ = std::fs::remove_file(&tmp);
        return std::fs::write(path, bytes);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("txp-safe-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn others(d: &Path, not: &str) -> Vec<PathBuf> {
        std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()).filter(|p| !p.ends_with(not)).collect()
    }

    #[test]
    fn ordinary_saves_replace_the_file_and_leave_nothing_else() {
        let d = dir("plain");
        let p = d.join("a.json");
        assert_eq!(read(&p).unwrap_err().kind(), ErrorKind::NotFound);
        write(&p, b"one").unwrap();
        write(&p, b"two").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"two");
        assert!(others(&d, "a.json").is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_file_that_cannot_be_read_yet_is_left_alone() {
        let d = dir("cloud");
        let p = d.join("a.json");
        let waiting = d.join(".a.json.icloud");
        std::fs::write(&waiting, "").unwrap();
        assert_ne!(read(&p).unwrap_err().kind(), ErrorKind::NotFound);
        assert!(write(&p, b"ours").is_err());
        assert!(!p.exists());
        // It arrives while the presentation is open.
        std::fs::remove_file(&waiting).unwrap();
        std::fs::write(&p, "theirs").unwrap();
        let told = write(&p, b"ours 2").unwrap_err().to_string();
        assert_eq!(std::fs::read(&p).unwrap(), b"theirs");
        let copies = others(&d, "a.json");
        assert_eq!(copies.len(), 1, "one copy, however often it is saved: {copies:?}");
        assert_eq!(std::fs::read(&copies[0]).unwrap(), b"ours 2");
        assert!(told.contains(&*copies[0].file_name().unwrap().to_string_lossy()), "{told}");
        // Opened again, it is an ordinary file.
        read(&p).unwrap();
        write(&p, b"new").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_damaged_file_that_changed_since_is_left_alone() {
        let d = dir("whole");
        let p = d.join("a.json");
        std::fs::write(&p, "{\"in").unwrap();
        keep_damaged(&p, read(&p).unwrap());
        std::fs::write(&p, "{\"ink\":{}}").unwrap();
        assert!(write(&p, b"ours").is_err());
        assert_eq!(std::fs::read(&p).unwrap(), b"{\"ink\":{}}");
        assert_eq!(std::fs::read(&others(&d, "a.json")[0]).unwrap(), b"ours");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn links_permissions_and_locked_files_stay() {
        use std::os::unix::fs::PermissionsExt;
        let d = dir("link");
        let (real, link) = (d.join("real.json"), d.join("link.json"));
        std::fs::write(&real, "a").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o640)).unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write(&link, b"b").unwrap();
        assert!(link.symlink_metadata().unwrap().is_symlink());
        assert_eq!(std::fs::read(&real).unwrap(), b"b");
        assert_eq!(real.metadata().unwrap().permissions().mode() & 0o777, 0o640);
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o440)).unwrap();
        // The administrator can write anything, so there is nothing to see then.
        if std::fs::OpenOptions::new().write(true).open(&real).is_err() {
            assert!(write(&real, b"c").is_err());
            assert_eq!(std::fs::read(&real).unwrap(), b"b");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }
}
