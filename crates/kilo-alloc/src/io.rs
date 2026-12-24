use core::ffi;

#[doc(alias = "IoResult")]
pub type Result<T> = core::result::Result<T, Error>;

#[cfg(unix)]
type IoErrorT = ffi::c_int;

#[cfg(windows)]
type IoErrorT = windows_sys::Win32::Foundation::WIN32_ERROR;

/// I/O error.
#[derive(Debug)]
#[doc(alias = "IoError")]
pub struct Error(IoErrorT);

impl Error {
    #[inline]
    pub fn last_os_error() -> Self {
        Self(get_last_os_error())
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(os error: {})", self.0)
    }
}

impl core::error::Error for Error {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        // https://doc.rust-lang.org/stable/src/core/io/error.rs.html#546
        // 2026-12-24: from the std definition
        None
    }
}

// wrappers ==

fn get_last_os_error() -> ffi::c_int {
    #[cfg(unix)]
    {
        #[cfg(target_os = "linux")]
        use libc::__errno_location as errno_ptr;

        #[cfg(any(
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd"
        ))]
        use libc::__error as errno_ptr;

        #[cfg(any(
            target_os = "android",
            target_os = "netbsd",
            target_os = "openbsd"
        ))]
        use libc::__errno as errno_ptr;

        unsafe { *errno_ptr() }
    }

    #[cfg(windows)]
    {
        // https://docs.rs/windows-sys/latest/windows_sys/Win32/Foundation/fn.GetLastError.html
        // pub unsafe extern "system" fn GetLastError() -> WIN32_ERROR
        unsafe { windows_sys::Win32::Foundation::GetLastError() }
    }
}

// == wrappers
