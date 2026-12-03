//! A folder of a test's own under the temporary directory, emptied first
//! and removed when the test is done (also when it fails): tests leave
//! nothing behind on a RAM disk.

use std::ffi::OsStr;
use std::ops::Deref;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("afm-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

/// Writes `bytes` to `dir/name`, a name some file systems refuse: true
/// when it was made. False - said, the test's checks of it then skipped -
/// only where the file system refuses the name itself: APFS a name that
/// is no UTF-8 (EILSEQ), NTFS a control character or `:` (an invalid
/// name), a file system of the network or FAT one of these (EINVAL).
/// On Linux every name is taken: a refusal there fails the test.
pub fn write_odd(dir: &Path, name: &OsStr, bytes: &[u8]) -> bool {
    match std::fs::write(dir.join(name), bytes) {
        Ok(()) => true,
        Err(e) if !cfg!(target_os = "linux") && refuses_the_name(&e) => {
            eprintln!("SKIPPED: this file system refuses the name {name:?}: {e}");
            false
        }
        Err(e) => panic!("{name:?}: {e}"),
    }
}

/// Whether `e` is a file system's refusal of a name as such.
fn refuses_the_name(e: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        matches!(e.raw_os_error(), Some(libc::EILSEQ | libc::EINVAL))
    }
    #[cfg(not(unix))]
    {
        e.kind() == std::io::ErrorKind::InvalidFilename
    }
}

impl Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<OsStr> for Scratch {
    fn as_ref(&self) -> &OsStr {
        self.0.as_os_str()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
