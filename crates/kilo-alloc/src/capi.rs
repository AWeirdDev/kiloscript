use core::{alloc, ffi, mem::MaybeUninit, ptr::null_mut};

use crate::{AllocError, RewindAlloc};

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_new(
    pages: usize,
    out: *mut OpaqueRewindAlloc,
) -> ffi::c_int {
    match RewindAlloc::new_pages(pages) {
        Ok(a) => {
            unsafe { out.cast::<RewindAlloc>().write(a) };
            0
        }
        Err(_) => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_alloc(
    kalloc: *mut OpaqueRewindAlloc,
    size: usize,
    align: usize,
    error_out: *mut ffi::c_int,
) -> *mut ffi::c_void {
    let rewind_alloc = unsafe { OpaqueRewindAlloc::ref_from_ptr(kalloc) };
    let layout = match alloc::Layout::from_size_align(size, align) {
        Ok(res) => res,
        Err(_) => {
            unsafe {
                *error_out = KallocError::LayoutError as ffi::c_int;
            };
            return null_mut();
        }
    };

    match rewind_alloc.allocate(layout) {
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
pub extern "C" fn kalloc_get_mark(kalloc: *mut OpaqueRewindAlloc) -> usize {
    let rewind_alloc = unsafe { OpaqueRewindAlloc::ref_from_ptr(kalloc) };
    rewind_alloc.get_mark()
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_rewind(kalloc: *mut OpaqueRewindAlloc, mark: usize) {
    let rewind_alloc = unsafe { OpaqueRewindAlloc::ref_from_ptr(kalloc) };
    unsafe {
        rewind_alloc.rewind(mark);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_trim(kalloc: *mut OpaqueRewindAlloc) -> ffi::c_int {
    let rewind_alloc = unsafe { OpaqueRewindAlloc::ref_from_ptr(kalloc) };
    match rewind_alloc.trim() {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kalloc_destroy(kalloc: *mut OpaqueRewindAlloc) {
    unsafe { kalloc.cast::<RewindAlloc>().drop_in_place() }
    // drop
}

#[repr(C)]
#[non_exhaustive]
pub enum KallocError {
    Io = -1,
    OutOfMemory = -2,
    AddressOverflow = -3,
    LayoutError = -4,
}

// utils ==

const OPAQUE_SIZE: usize = size_of::<RewindAlloc>();
type OpaqueData = [u8; OPAQUE_SIZE];

#[repr(C, align(8))]
pub struct OpaqueRewindAlloc {
    inner: MaybeUninit<OpaqueData>, // it MAY have padding, we dont know
}

const _: () = {
    assert!(size_of::<OpaqueRewindAlloc>() >= size_of::<RewindAlloc>());
    assert!(align_of::<OpaqueRewindAlloc>() >= align_of::<RewindAlloc>());

    // C header compatibility
    // FIXME: is there a better way other than a header generator?
    assert!(size_of::<RewindAlloc>() == size_of::<*mut u8>() * 5);
    assert!(align_of::<RewindAlloc>() >= align_of::<*mut u8>());
};

impl OpaqueRewindAlloc {
    pub fn new(inner: RewindAlloc) -> Self {
        let mut raw = MaybeUninit::<OpaqueData>::uninit();
        unsafe {
            raw.as_mut_ptr().cast::<RewindAlloc>().write(inner);
        }
        Self { inner: raw }
    }

    #[inline]
    pub fn uninit() -> Self {
        Self {
            inner: MaybeUninit::uninit(),
        }
    }

    pub unsafe fn ref_from_ptr(
        ptr: *mut OpaqueRewindAlloc,
    ) -> &'static mut RewindAlloc {
        unsafe { &mut *(ptr as *mut RewindAlloc) }
    }

    pub unsafe fn from_raw(raw: *mut OpaqueRewindAlloc) -> Self {
        unsafe { raw.read() }
    }
}

impl Drop for OpaqueRewindAlloc {
    fn drop(&mut self) {
        unsafe {
            self.inner
                .as_mut_ptr()
                .cast::<RewindAlloc>()
                .drop_in_place()
        };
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
