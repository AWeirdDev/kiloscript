use std::{io, marker::PhantomData, mem, ops, ptr::NonNull};

#[derive(Debug)]
pub struct VirtualMemoryMapping {
    ptr: *mut u8,
    len: usize,
}

impl VirtualMemoryMapping {
    pub fn new(options: MemoryMapOptions) -> io::Result<Self> {
        #[cfg(unix)]
        {
            let len = options.len;
            unsafe { unix::memory_map(options) }.map(|ptr| Self { ptr, len })
        }
    }

    pub fn set_protection(
        &mut self,
        len: usize,
        protection: Protection,
    ) -> io::Result<()> {
        #[cfg(unix)]
        {
            unsafe { unix::set_protection(self.ptr, len, protection) }
        }
    }

    #[inline]
    fn unmap(&mut self) -> io::Result<()> {
        //                   ^^^^ needs to be exclusive
        #[cfg(unix)]
        {
            unsafe { unix::remove_memory_map(self.ptr, self.len) }
        }
    }

    /// Removes the mapping.
    #[inline]
    pub fn remove(mut self) -> io::Result<()> {
        self.unmap()
    }
}

// reference (handle) related

impl VirtualMemoryMapping {
    #[inline]
    pub fn get_ref<T>(&self, block: BlockRef<T>) -> &T {
        unsafe { block.get_ref::<T>(self) }
    }
}

// FIXME: I don't really want rust's panic to get compiled in
//        i think we can set the panic handler, but that's besides the point
impl Drop for VirtualMemoryMapping {
    fn drop(&mut self) {
        match self.unmap() {
            Ok(_) => (),
            Err(sys_err) => {
                panic!("failed to decommit pages: {sys_err:?}");
            }
        }
    }
}

// block ==

/// A memory block.
///
/// It can be treated like a reference as well.
#[derive(Clone, Copy)]
pub struct UnsafeBlock {
    offset: usize,
}

impl UnsafeBlock {
    #[inline]
    pub const unsafe fn get_ptr_mut_unchecked(
        &self,
        mmap: &VirtualMemoryMapping,
    ) -> *mut u8 {
        mmap.ptr.wrapping_add(self.offset)
    }

    #[inline]
    pub const fn maybe_get_ptr_mut(
        &self,
        mmap: &VirtualMemoryMapping,
    ) -> Option<*mut u8> {
        if self.offset > mmap.len {
            None
        } else {
            Some(unsafe { self.get_ptr_mut_unchecked(mmap) })
        }
    }

    #[inline]
    pub const fn get_ptr_mut(&self, mmap: &VirtualMemoryMapping) -> *mut u8 {
        self.maybe_get_ptr_mut(mmap)
            .expect("block exceeds mapped memory")
    }

    #[inline]
    pub unsafe fn maybe_get_mut<'a, T>(
        &self,
        mmap: &'a VirtualMemoryMapping,
    ) -> Option<&'a mut T> {
        self.maybe_get_ptr_mut(mmap)
            .map(|src| unsafe { mem::transmute(src) })
    }

    #[inline]
    pub const unsafe fn get_mut_unchecked<'a, T>(
        &self,
        mmap: &'a VirtualMemoryMapping,
    ) -> &'a mut T {
        unsafe { mem::transmute(self.get_ptr_mut_unchecked(mmap)) }
    }

    #[inline]
    pub const unsafe fn get_mut<'a, T>(
        &self,
        mmap: &'a VirtualMemoryMapping,
    ) -> &'a mut T {
        unsafe { mem::transmute(self.get_ptr_mut(mmap)) }
    }

    #[inline]
    pub unsafe fn maybe_get_ref<'a, T>(
        &self,
        mmap: &'a VirtualMemoryMapping,
    ) -> Option<&'a T> {
        self.maybe_get_ptr_mut(mmap)
            .map(|src| unsafe { mem::transmute(src) })
    }

    #[inline]
    pub const unsafe fn get_ref_unchecked<'a, T>(
        &self,
        mmap: &'a VirtualMemoryMapping,
    ) -> &'a T {
        unsafe { mem::transmute(self.get_ptr_mut_unchecked(mmap)) }
    }

    #[inline]
    pub const unsafe fn get_ref<'a, T>(
        &self,
        mmap: &'a VirtualMemoryMapping,
    ) -> &'a T {
        unsafe { mem::transmute(self.get_ptr_mut(mmap)) }
    }
}

/// A reference to a block of memory mapped with [`VirtualMemoryMapping`].
///
/// This struct is a guarantee that it must be valid memory, and the lifetime
/// must match.
#[derive(Clone, Copy)]
pub struct BlockRef<'a, T> {
    _phantom: PhantomData<&'a fn() -> T>,
    block: UnsafeBlock,
}

impl<'a, T> ops::Deref for BlockRef<'a, T> {
    type Target = UnsafeBlock;
    fn deref(&self) -> &Self::Target {
        &self.block
    }
}

// impl BlockRef<'a> {}

// == block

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
        Anonymous => (libc::MAP_ANONYMOUS, win::MEM_COMMIT),
        NoReserve => (libc::MAP_NORESERVE, win::MEM_RESERVE),
    }
}

impl Default for Flags {
    fn default() -> Self {
        Self::Anonymous
    }
}

#[derive(Debug, Default)]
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
    use std::{ffi, io, ptr};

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
            libc::mmap(
                addr.map_or(ptr::null_mut(), ptr::NonNull::as_ptr)
                    as *mut ffi::c_void,
                len,
                protection.value(),
                flags.value(),
                -1,
                offset as _,
            )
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
    pub fn get_page_size() -> usize {
        unsafe { libc::sysconf(libc::_SC_PAGESIZE) as _ }
    }
}

// == ffi

// utilities ==

#[inline]
pub fn get_page_size() -> usize {
    #[cfg(unix)]
    unix::get_page_size()
}

// == utilities

#[test]
fn test_page_size() {
    assert!(get_page_size() > 0);
}

#[test]
#[cfg(unix)]
fn test_simple_map() -> Result<(), Box<dyn std::error::Error>> {
    let mem = VirtualMemoryMapping::new(MemoryMapOptions::default())?;
    mem.remove()?;
    Ok(())
}
