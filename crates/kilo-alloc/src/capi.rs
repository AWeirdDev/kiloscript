use std::{ffi, ptr::null_mut};

use crate::{AllocError, RewindAlloc};

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_new(pages: usize) -> *mut ffi::c_void {
    let alloc = match RewindAlloc::new_pages(pages) {
        Ok(o) => Box::new(o),
        Err(_) => return null_mut(),
    };

    Box::into_raw(alloc) as _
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

// == utils
