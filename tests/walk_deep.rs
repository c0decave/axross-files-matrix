//! A walk of a chain of folders thousands deep: the walk keeps each
//! folder's parent and name, not its whole path (a path a folder made the
//! walk's own memory quadratic - with names of 255 bytes, 128 MB at the
//! default's 1024 levels). One test in this file: the process's peak
//! memory is its own.

#[cfg(target_os = "linux")]
#[test]
fn a_deep_chain_is_walked_in_little_memory() {
    use axross_files_matrix::walk::{Limits, Source, walk_blocking};
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    fn peak_kb() -> u64 {
        std::fs::read_to_string("/proc/self/status")
            .unwrap()
            .lines()
            .find(|l| l.starts_with("VmHWM"))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse().ok())
            .unwrap()
    }

    let dir = std::env::temp_dir().join(format!("afm-walk-deep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // (3500 levels of one-letter names: 7 KB at the bottom, 12 MB of paths
    // in all - some sandboxes refuse a path longer than 8 KB even to a
    // folder opened relative to the one above)
    const LEVELS: usize = 3500;
    let name = c"d";
    let c = std::ffi::CString::new(dir.as_os_str().as_bytes()).unwrap();
    // SAFETY: plain descriptor calls on NUL-ended names
    unsafe {
        let mut fd = libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY);
        assert!(fd >= 0);
        for _ in 0..LEVELS {
            assert_eq!(libc::mkdirat(fd, name.as_ptr(), 0o755), 0);
            let next = libc::openat(fd, name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY);
            assert!(next >= 0);
            libc::close(fd);
            fd = next;
        }
        libc::close(fd);
    }
    let before = peak_kb();
    let (tree, status) = walk_blocking(
        Source::Local {
            root: dir.clone(),
            skip: vec![],
            auto_depth: None,
        },
        Limits {
            max_depth: 4000,
            ..Limits::default()
        },
        OsStr::new("r"),
    );
    let more = peak_kb().saturating_sub(before) / 1024;
    let _ = std::fs::remove_dir_all(&dir);
    eprintln!("{LEVELS} levels: {} nodes, peak {more} MB more", tree.len());
    assert!(status.error.is_none(), "{status:?}");
    assert_eq!(tree.len(), LEVELS + 1);
    // (before: 25 MB here; now 3)
    assert!(more < 10, "{more} MB more at the peak");
}
