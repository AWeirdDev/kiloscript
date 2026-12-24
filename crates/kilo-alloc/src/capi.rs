use core::{
    ffi, mem,
    ptr::{NonNull, null_mut},
};

use crate::{AllocError, RewindAlloc, io};

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_new(pages: usize) -> *mut ffi::c_void {
    let alloc = match RewindAlloc::new_pages(pages)
        .and_then(|alloc| Boxed::new(alloc))
    {
        Ok(a) => a,
        Err(_) => return null_mut(),
    };

    Boxed::into_raw(alloc) as _
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_alloc(
    kalloc: *mut ffi::c_void,
    size: usize,
    error_out: *mut ffi::c_int,
) -> *mut ffi::c_void {
    let rewind_alloc = unsafe { get_rewind_alloc(kalloc) };
    match rewind_alloc.allocate(size) {
        Ok(ptr) => ptr.as_ptr() as _,
        Err(err) => {
            let out = match err {
                AllocError::Io(_) => KallocError::Io,
                AllocError::OutOfMemory => KallocError::OutOfMemory,
                AllocError::AddressOverflow => KallocError::AddressOverflow,
            } as ffi::c_int;
            unsafe {
                *error_out = out;
            }
            null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_get_mark(kalloc: *mut ffi::c_void) -> usize {
    let rewind_alloc = unsafe { get_rewind_alloc(kalloc) };
    rewind_alloc.get_mark()
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_rewind(kalloc: *mut ffi::c_void, mark: usize) {
    let rewind_alloc = unsafe { get_rewind_alloc(kalloc) };
    unsafe {
        rewind_alloc.rewind(mark);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_trim(kalloc: *mut ffi::c_void) -> ffi::c_int {
    let rewind_alloc = unsafe { get_rewind_alloc(kalloc) };
    match rewind_alloc.trim() {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_destroy(kalloc: *mut ffi::c_void) -> ffi::c_int {
    let _ = match unsafe { Boxed::from_raw(kalloc) } {
        Some(a) => a,
        None => return -1,
    };
    0
}

#[repr(C)]
pub enum KallocError {
    Io = -1,
    OutOfMemory = -2,
    AddressOverflow = -3,
}

// utils ==

unsafe fn get_rewind_alloc(
    target: *mut ffi::c_void,
) -> &'static mut RewindAlloc {
    unsafe { &mut *(target as *mut RewindAlloc) }
}

#[doc(alias = "Box")]
pub struct Boxed<T> {
    inner: NonNull<T>,
}

impl<T> Boxed<T> {
    const _0: () = {
        assert!(align_of::<T>() <= align_of::<libc::max_align_t>());
    };
    pub fn new(x: T) -> io::Result<Self> {
        // HACK: it seems like if you remove this line, rust won't actually
        // evaluate it. this tricks rustc into thinking it's actually being used
        let _check = Self::_0;

        let raw = unsafe { libc::malloc(size_of::<T>()) };
        let slot = match NonNull::new(raw) {
            Some(ptr) => ptr.cast::<T>(),
            None => return Err(io::Error::last_os_error()),
        };
        unsafe {
            slot.write(x);
        };
        Ok(Self { inner: slot })
    }

    pub fn into_raw(x: Boxed<T>) -> *mut T {
        let ptr = x.inner.as_ptr();
        mem::forget(x);
        ptr
    }

    #[inline]
    pub unsafe fn from_raw(raw: *mut T) -> Option<Self> {
        Some(Self {
            inner: NonNull::new(raw)?,
        })
    }
}

impl<T> core::ops::Deref for Boxed<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { self.inner.as_ref() }
    }
}

impl<T> Drop for Boxed<T> {
    fn drop(&mut self) {
        // drop
        let _ = unsafe { self.inner.as_ptr().read() };

        unsafe {
            libc::free(self.inner.as_ptr() as *mut ffi::c_void);
        }
    }
}

// == utils

// see [capi.rs]
//
// because the C api needs to first malloc the struct to create an opaque
// handle, we need to make sure the alignment <= that of max_align_t
//
// https://en.cppreference.com/cpp/types/max_align_t
// > Pointers returned by allocation functions such as std::malloc are suitably aligned
// > for any object, which means they are aligned at least as strictly as std::max_align_t.
// #[cfg(feature = "capi")]
const _: () =
    assert!(align_of::<RewindAlloc>() <= align_of::<libc::max_align_t>());
