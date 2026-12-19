use std::{ffi::CString, io, os::unix::ffi::OsStrExt, path::Path};

fn cpath(path: &Path) -> io::Result<CString> {
    Ok(CString::new(path.as_os_str().as_bytes())?)
}

// A separate existence check followed by std::fs::rename could clobber
// a destination created between the two calls.
pub fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    let (src, dst) = (cpath(from)?, cpath(to)?);
    // SAFETY: both C strings are valid until the syscall returns.
    #[cfg(target_os = "macos")]
    let result = unsafe { libc::renamex_np(src.as_ptr(), dst.as_ptr(), libc::RENAME_EXCL) };
    #[cfg(target_os = "linux")]
    let result = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            src.as_ptr(),
            libc::AT_FDCWD,
            dst.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(target_os = "macos")]
pub fn trash(path: &Path) -> io::Result<()> {
    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        fn FSPathMoveObjectToTrashSync(
            source: *const libc::c_char,
            target: *mut *mut libc::c_char,
            options: u32,
        ) -> i32;
    }
    let source = cpath(&std::path::absolute(path)?)?;
    // SAFETY: CoreServices borrows the path synchronously. We don't
    // request an allocated return path or any special move options.
    let status = unsafe { FSPathMoveObjectToTrashSync(source.as_ptr(), std::ptr::null_mut(), 0) };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "Trash unavailable (macOS status {status}). Nothing was permanently deleted."
        )))
    }
}

#[cfg(target_os = "linux")]
#[path = "linux_trash.rs"]
mod linux_trash;
#[cfg(target_os = "linux")]
pub use linux_trash::trash;

pub fn timestamp(time: std::time::SystemTime) -> io::Result<String> {
    use std::time::UNIX_EPOCH;
    let seconds = match time.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64) - i64::from(e.duration().subsec_nanos() != 0),
    };
    let seconds = seconds as libc::time_t;
    let mut out = std::mem::MaybeUninit::uninit();
    // SAFETY: localtime_r initializes out on success.
    let t = unsafe {
        if libc::localtime_r(&seconds, out.as_mut_ptr()).is_null() {
            return Err(io::Error::last_os_error());
        }
        out.assume_init()
    };
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        t.tm_year + 1900,
        t.tm_mon + 1,
        t.tm_mday,
        t.tm_hour,
        t.tm_min,
        t.tm_sec
    ))
}
