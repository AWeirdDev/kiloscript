use crate::io;
use core::ptr::NonNull;

/// Virtual memory mapping.
#[derive(Debug)]
pub struct VirtualMemoryMapping {
    ptr: NonNull<u8>,
    len: usize,
}

impl VirtualMemoryMapping {
    #[inline]
    pub fn new(options: MemoryMapOptions) -> io::Result<Self> {
        #[cfg(unix)]
        {
            let len = options.len;
            unsafe { unix::memory_map(options) }.map(|ptr| Self {
                // FIXME: should we make it a part of some kind of an error instead?
                ptr: NonNull::new(ptr).expect(
                    "got NULL after mmap when creating VirtualMemoryMapping",
                ),
                len,
            })
        }
    }

    #[inline]
    pub fn set_protection(
        &mut self,
        len: usize,
        protection: Protection,
    ) -> io::Result<()> {
        #[cfg(unix)]
        {
            unsafe { unix::set_protection(self.ptr.as_ptr(), len, protection) }
        }
    }

    pub fn trim(&self, offset: usize, len: usize) -> io::Result<()> {
        #[cfg(unix)]
        {
            let start = unsafe { self.ptr.add(offset) };
            unsafe {
                unix::memory_map(
                    MemoryMapOptions::builder()
                        .addr(start)
                        .flags(Flags::UnixFixedAnonymous)
                        .protection(Protection::NoAccess)
                        .len(len)
                        .offset(0)
                        .build(),
                )?;
            }

            Ok(())
        }
    }

    #[inline]
    pub const fn as_ptr(&self) -> NonNull<u8> {
        self.ptr
    }

    #[inline]
    pub const fn size(&self) -> usize {
        self.len
    }

    #[inline]
    fn unmap(&mut self) -> io::Result<()> {
        #[cfg(unix)]
        {
            unsafe { unix::remove_memory_map(self.ptr.as_ptr(), self.len) }
        }
    }
}

impl Drop for VirtualMemoryMapping {
    fn drop(&mut self) {
        match self.unmap() {
            Ok(_) => (),
            Err(sys_err) => {
                // TASK(20261224-150545)
                panic!("failed to decommit pages: {sys_err:?}");
            }
        }
    }
}

// ffi ==

// mmap(2)
#[cfg(unix)]
type UnixFlagT = libc::c_int;

// DWORD is a 32-bit unsigned integer.
//
//      typedef unsigned long DWORD, *PDWORD, *LPDWORD;
//
// https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-dtyp/262627d8-3418-4627-9218-4ffe110850b2
#[cfg(windows)]
type WindowsFlagT = u32;

macro_rules! platform_opt {
    (
        $(#[$emeta:meta])*
        $vis:vis enum $enum_name:ident ($unix_ty:ty, $win_ty:ty) {
            $(
                $(#[$meta:meta])*
                $name:ident => ($unix:expr, $win:expr)
            ),+ $(,)?
        }
    ) => {
        $(#[$emeta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $enum_name {
            $(
                $(#[$meta])*
                #[cfg_attr(unix, doc = stringify!($unix))]
                #[cfg_attr(windows, doc = stringify!($win))]
                $name,
            )+
        }

        impl $enum_name {
            #[cfg(unix)]
            pub const fn value(&self) -> $unix_ty {
                match self {
                    $( Self::$name => $unix, )+
                }
            }

            #[cfg(windows)]
            pub const fn value(&self) -> $win_ty {
                match self {
                    $( Self::$name => $win, )+
                }
            }
        }
    };
}

platform_opt! {
    pub enum Protection (UnixFlagT, WindowsFlagT) {
        NoAccess      => (libc::PROT_NONE, windows_sys::Win32::System::Memory::PAGE_NOACCESS),
        ReadOnly      => (libc::PROT_READ, windows_sys::Win32::System::Memory::PAGE_READONLY),
        ReadWrite     => (
            libc::PROT_READ | libc::PROT_WRITE,
            windows_sys::Win32::System::Memory::PAGE_READWRITE
        ),
        Execute       => (libc::PROT_EXEC, windows_sys::Win32::System::Memory::PAGE_EXECUTE),
        ReadExecute   => (
            libc::PROT_READ | libc::PROT_EXEC,
            windows_sys::Win32::System::Memory::PAGE_EXECUTE_READ
        ),
        ReadWriteExecute => (
            libc::PROT_READ | libc::PROT_WRITE | libc::PROT_EXEC,
            windows_sys::Win32::System::Memory::PAGE_EXECUTE_READWRITE
        ),
    }
}

impl Default for Protection {
    fn default() -> Self {
        Self::NoAccess
    }
}

platform_opt! {
    /// General flags.
    pub enum Flags (UnixFlagT, WindowsFlagT) {
        Shared    => (libc::MAP_SHARED, win::FILE_MAP_WRITE),
        Private   => (libc::MAP_PRIVATE, win::FILE_MAP_COPY),
        Anonymous => (libc::MAP_ANONYMOUS | libc::MAP_PRIVATE, win::MEM_COMMIT),
        NoReserve => (libc::MAP_NORESERVE, win::MEM_RESERVE),
        UnixFixedAnonymous => (
            libc::MAP_FIXED | libc::MAP_ANONYMOUS | libc::MAP_PRIVATE,
            usize::MAX // note: this is a placeholder!
        ),
    }
}

impl Default for Flags {
    fn default() -> Self {
        Self::Anonymous
    }
}

#[derive(Debug, bon::Builder)]
pub struct MemoryMapOptions {
    pub protection: Protection,
    pub flags: Flags,
    pub len: usize,

    /// Starting address, if any.
    pub addr: Option<NonNull<u8>>,

    /// Must be a multiple of the page size.
    pub offset: usize,
}

#[cfg(unix)]
mod unix {
    use crate::io;
    use core::{ffi, ptr};

    use super::{MemoryMapOptions, Protection};

    /// mmap(2)
    #[inline]
    pub unsafe fn memory_map(
        MemoryMapOptions {
            addr,
            protection,
            flags,
            len,
            offset,
        }: MemoryMapOptions,
    ) -> io::Result<*mut u8> {
        let result = unsafe {
            #[cfg(not(miri))]
            {
                // miri:
                // error: unsupported operation:
                // Miri does not support calls to mmap/mprotect with protections other
                // than PROT_READ and PROT_READ|PROT_WRITE
                libc::mmap(
                    addr.map_or(ptr::null_mut(), ptr::NonNull::as_ptr)
                        as *mut ffi::c_void,
                    len,
                    protection.value(),
                    flags.value(),
                    -1, // fd
                    offset as _,
                )
            }
            #[cfg(miri)]
            {
                let _ = (flags, protection); // unused

                // note: memory won't be freed!
                // but that's the workaround. pretty sure your computer has more ram than i do
                libc::mmap(
                    addr.map_or(ptr::null_mut(), ptr::NonNull::as_ptr)
                        as *mut ffi::c_void,
                    len,
                    Protection::ReadWrite.value(),
                    crate::wrapper::Flags::Anonymous.value(),
                    -1, // fd
                    offset as _,
                )
            }
        };
        if result == libc::MAP_FAILED {
            Err(io::Error::last_os_error())
        } else {
            Ok(result as *mut u8)
        }
    }

    /// munmap(2)
    #[inline]
    pub unsafe fn remove_memory_map(
        addr: *mut u8,
        len: usize,
    ) -> io::Result<()> {
        let result = unsafe { libc::munmap(addr as *mut ffi::c_void, len) };
        if result != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Changes the specified pages to have protection.
    ///
    /// The provided `addr` must be aligned to a page boundary.
    ///
    /// mprotect(2)
    #[inline]
    pub unsafe fn set_protection(
        addr: *mut u8,
        len: usize,
        protection: Protection,
    ) -> io::Result<()> {
        let result = unsafe {
            libc::mprotect(addr as *mut ffi::c_void, len, protection.value())
        };
        if result != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    #[inline]
    pub fn get_page_size() -> io::Result<usize> {
        let res = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        if res == -1 {
            Err(io::Error::last_os_error())
        } else {
            Ok(res as usize)
        }
    }
}

// == ffi

// utilities ==

#[inline]
pub fn get_page_size() -> io::Result<usize> {
    #[cfg(unix)]
    unix::get_page_size()
}

// == utilities

#[cfg(test)]
mod tests {
    // yes thank you
    extern crate std;
    use std::boxed::Box;

    use super::*;

    #[test]
    fn test_page_size() {
        assert!(get_page_size().unwrap() > 0);
    }

    #[test]
    #[cfg(unix)]
    fn test_simple_map() -> Result<(), Box<dyn std::error::Error>> {
        let _ = VirtualMemoryMapping::new(
            MemoryMapOptions::builder()
                .offset(0)
                .flags(Flags::Anonymous)
                .protection(Protection::NoAccess)
                .len(10)
                .build(),
        )?;
        Ok(())
    }
}
