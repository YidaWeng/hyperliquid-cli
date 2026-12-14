//! Owner-only file helpers: private directories (0700), private files (0600),
//! atomic replacement and advisory locks.
//!
//! Every place that writes secrets or state next to secrets goes through here so
//! the Unix mode handling exists once.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const DIR_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;
const LOCK_POLL: Duration = Duration::from_millis(25);
pub(crate) const TEMP_NAME_ATTEMPTS: u32 = 16;

/// A suffix no other process or call shares, for a temporary file or
/// directory created beside its target. A name that is taken anyway is retried
/// up to [`TEMP_NAME_ATTEMPTS`] times.
pub(crate) fn unique_suffix() -> String {
    format!("{}-{:032x}", std::process::id(), rand::random::<u128>())
}

/// `OpenOptions` that create files with `mode` on Unix.
#[must_use]
pub fn open_options_with_mode(mode: u32) -> OpenOptions {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(mode);
    }
    #[cfg(not(unix))]
    let _ = mode;
    options
}

fn dir_builder(recursive: bool) -> DirBuilder {
    let mut builder = DirBuilder::new();
    builder.recursive(recursive);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(DIR_MODE);
    }
    builder
}

/// Create `dir` and any missing parents; new directories are owner-only (0700).
pub fn create_dir_all(dir: &Path) -> std::io::Result<()> {
    dir_builder(true).create(dir)
}

/// Create exactly one new owner-only directory; fails if it already exists.
pub fn create_new_dir(dir: &Path) -> std::io::Result<()> {
    dir_builder(false).create(dir)
}

/// Replace `path` with `contents` atomically and owner-only.
///
/// The bytes go to a temp file created with `create_new` and mode 0600 in the
/// target directory, are fsynced, then renamed over `path`. A crash leaves
/// either the old file or the new one, never a truncated file. Missing parent
/// directories are created with mode 0700.
pub fn write_atomic(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    create_dir_all(parent)?;
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());

    let mut attempt = 0_u32;
    let (tmp_path, mut tmp) = loop {
        let tmp_path = parent.join(format!(".{file_name}.{}.tmp", unique_suffix()));
        match open_options_with_mode(FILE_MODE)
            .write(true)
            .create_new(true)
            .open(&tmp_path)
        {
            Ok(file) => break (tmp_path, file),
            Err(err)
                if err.kind() == std::io::ErrorKind::AlreadyExists
                    && attempt < TEMP_NAME_ATTEMPTS =>
            {
                attempt += 1;
            }
            Err(err) => return Err(err),
        }
    };

    let written = tmp
        .write_all(contents)
        .and_then(|()| tmp.sync_all())
        .and_then(|()| std::fs::rename(&tmp_path, path));
    if let Err(err) = written {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err);
    }
    #[cfg(unix)]
    if let Ok(dir) = File::open(parent) {
        let _ = dir.sync_all();
    }
    Ok(())
}

/// Why [`write_new`] failed.
#[derive(Debug)]
pub enum WriteNewError {
    /// The file was not created, or was removed after a failed write.
    NotWritten(std::io::Error),
    /// The file is complete, but a directory entry that reaches it could not
    /// be synced and may not survive a crash. The file is kept.
    NotDurable {
        /// The file that was written.
        path: PathBuf,
        /// The failed directory operation.
        source: std::io::Error,
    },
}

impl std::fmt::Display for WriteNewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotWritten(err) => write!(f, "{err}"),
            Self::NotDurable { path, source } => write!(
                f,
                "the file was written to {}, but a directory entry could not be synced ({source})",
                path.display()
            ),
        }
    }
}

impl std::error::Error for WriteNewError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotWritten(err) => Some(err),
            Self::NotDurable { source, .. } => Some(source),
        }
    }
}

/// Create `path` with `contents` and owner-only mode; fail if it already exists.
///
/// Unlike [`write_atomic`], this never replaces a file. The bytes are written
/// and fsynced, and every new directory entry is synced, before returning, so a
/// caller may submit an action that depends on the file existing. Missing
/// parent directories are created with mode 0700. No owner-only mode can be
/// guaranteed off Unix, so the call is refused there.
pub fn write_new(path: &Path, contents: &[u8]) -> Result<(), WriteNewError> {
    #[cfg(unix)]
    {
        write_new_unix(path, contents)
    }

    #[cfg(not(unix))]
    {
        let _ = (path, contents);
        Err(WriteNewError::NotWritten(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "writing a private key to a file is not supported on this platform; omit --key-file to print the key",
        )))
    }
}

#[cfg(unix)]
fn write_new_unix(path: &Path, contents: &[u8]) -> Result<(), WriteNewError> {
    let parent = parent_or_current(path);
    let created = missing_dirs(parent).map_err(WriteNewError::NotWritten)?;
    create_dir_all(parent).map_err(WriteNewError::NotWritten)?;
    let mut file = open_options_with_mode(FILE_MODE)
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(WriteNewError::NotWritten)?;
    let written = file.write_all(contents).and_then(|()| file.sync_all());
    drop(file);
    if let Err(err) = written {
        let _ = std::fs::remove_file(path);
        return Err(WriteNewError::NotWritten(err));
    }
    // The bytes are durable; now make every directory entry that reaches them
    // durable too, from the file's parent up through the created ancestors.
    for dir in std::iter::once(parent).chain(created.iter().map(|dir| parent_or_current(dir))) {
        sync_directory(dir).map_err(|source| WriteNewError::NotDurable {
            path: path.to_path_buf(),
            source,
        })?;
    }
    Ok(())
}

/// The parent of `path`, or the current directory for a relative name.
#[cfg(unix)]
fn parent_or_current(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Directories under `dir` that do not exist yet, deepest first.
#[cfg(unix)]
fn missing_dirs(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut missing = Vec::new();
    let mut current = Some(dir);
    while let Some(path) = current {
        match std::fs::symlink_metadata(path) {
            Ok(_) => break,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                missing.push(path.to_path_buf());
                current = path
                    .parent()
                    .filter(|parent| !parent.as_os_str().is_empty());
            }
            Err(err) => return Err(err),
        }
    }
    Ok(missing)
}

/// Flush the directory entry changes of `dir`.
#[cfg(unix)]
fn sync_directory(dir: &Path) -> std::io::Result<()> {
    File::open(dir)?.sync_all()
}

/// Why [`FileLock::acquire`] failed.
#[derive(Debug)]
pub enum LockError {
    Io(std::io::Error),
    /// Another process still held the lock after the wait.
    Busy,
}

/// Advisory lock on `<path>.lock`, released when dropped.
#[derive(Debug)]
pub struct FileLock {
    _file: File,
}

impl FileLock {
    /// Lock the sibling `<path>.lock` file, waiting up to `wait` for another process.
    pub fn acquire(path: &Path, wait: Duration) -> Result<Self, LockError> {
        let mut lock_name = path.as_os_str().to_os_string();
        lock_name.push(".lock");
        let lock_path = PathBuf::from(lock_name);
        if let Some(parent) = lock_path.parent() {
            create_dir_all(parent).map_err(LockError::Io)?;
        }
        let file = open_options_with_mode(FILE_MODE)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(LockError::Io)?;

        let deadline = Instant::now() + wait;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self { _file: file }),
                Err(std::fs::TryLockError::WouldBlock) if Instant::now() < deadline => {
                    std::thread::sleep(LOCK_POLL);
                }
                Err(std::fs::TryLockError::WouldBlock) => return Err(LockError::Busy),
                Err(std::fs::TryLockError::Error(err)) => return Err(LockError::Io(err)),
            }
        }
    }
}

/// The mode of `path` when group or others can access it.
#[cfg(unix)]
#[must_use]
pub fn loose_mode(path: &Path) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(path).ok()?.permissions().mode() & 0o777;
    (mode & 0o077 != 0).then_some(mode)
}

#[cfg(not(unix))]
#[must_use]
pub fn loose_mode(_path: &Path) -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_atomic_replaces_contents_and_leaves_no_temp_files() {
        let tmp = tempfile::TempDir::new().unwrap();
        let path = tmp.path().join("nested").join("state.json");
        write_atomic(&path, b"one").unwrap();
        write_atomic(&path, b"two").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"two");
        let leftovers: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(leftovers.len(), 1, "unexpected files: {leftovers:?}");
    }

    #[cfg(unix)]
    #[test]
    fn write_new_creates_owner_only_and_refuses_to_replace() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::TempDir::new().unwrap();
        let path = tmp.path().join("nested").join("deeper").join("agent.key");
        write_new(&path, b"one\n").unwrap();
        let file_mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(file_mode, 0o600);
        for dir in [
            path.parent().unwrap(),
            path.parent().unwrap().parent().unwrap(),
        ] {
            let dir_mode = std::fs::metadata(dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(dir_mode, 0o700);
        }

        let err = write_new(&path, b"two\n").unwrap_err();
        assert!(
            matches!(
                &err,
                WriteNewError::NotWritten(source)
                    if source.kind() == std::io::ErrorKind::AlreadyExists
            ),
            "{err:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"one\n");
    }

    #[cfg(unix)]
    #[test]
    fn write_new_reports_an_ancestor_it_cannot_sync_and_keeps_the_file() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::TempDir::new().unwrap();
        let ancestor = tmp.path().join("locked");
        std::fs::create_dir(&ancestor).unwrap();
        std::fs::set_permissions(&ancestor, std::fs::Permissions::from_mode(0o300)).unwrap();
        let path = ancestor.join("new").join("agent.key");

        let result = write_new(&path, b"secret\n");
        std::fs::set_permissions(&ancestor, std::fs::Permissions::from_mode(0o700)).unwrap();

        assert!(
            matches!(&result, Err(WriteNewError::NotDurable { .. })),
            "{result:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"secret\n");
    }

    #[cfg(unix)]
    #[test]
    fn files_and_directories_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::TempDir::new().unwrap();
        let path = tmp.path().join("nested").join("state.json");
        write_atomic(&path, b"secret").unwrap();
        let file_mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let dir_mode = std::fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(file_mode, 0o600);
        assert_eq!(dir_mode, 0o700);
        assert_eq!(loose_mode(&path), None);
    }

    #[test]
    fn lock_is_exclusive_until_dropped() {
        let tmp = tempfile::TempDir::new().unwrap();
        let path = tmp.path().join("config.json");
        let first = FileLock::acquire(&path, Duration::ZERO).unwrap();
        assert!(matches!(
            FileLock::acquire(&path, Duration::ZERO),
            Err(LockError::Busy)
        ));
        drop(first);
        FileLock::acquire(&path, Duration::from_secs(5)).unwrap();
    }
}
