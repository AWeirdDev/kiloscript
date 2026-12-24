use crate::io;

use core::ptr::NonNull;

use crate::wrapper::{
    Flags, MemoryMapOptions, Protection, VirtualMemoryMapping, get_page_size,
};

/// A non-threadsafe virtual memory allocator that rewinds checkpoints
/// in LIFO order.
pub struct RewindAlloc {
    buf: VirtualMemoryMapping,
    offset: usize,
    accessible: usize,
    page_size: usize,
}

impl RewindAlloc {
    #[inline]
    pub fn new_pages(pages: usize) -> io::Result<Self> {
        let page_size = get_page_size()?;
        let map = VirtualMemoryMapping::new(
            MemoryMapOptions::builder()
                .len(page_size * pages)
                .offset(0)
                .flags(Flags::Anonymous)
                .protection(Protection::NoAccess)
                .build(),
        )?;
        Ok(Self {
            buf: map,
            offset: 0,
            accessible: 0,
            page_size,
        })
    }

    pub fn allocate(&mut self, size: usize) -> Result<NonNull<u8>, AllocError> {
        let end = self
            .offset
            .checked_add(size)
            .ok_or(AllocError::AddressOverflow)?;
        if end > self.buf.size() {
            return Err(AllocError::OutOfMemory);
        }

        if end > self.accessible {
            let new_accessible = end.next_multiple_of(self.page_size);
            self.buf
                .set_protection(new_accessible, Protection::ReadWrite)?;
            self.accessible = new_accessible;
        }

        let start = self.offset;
        self.offset = end;

        Ok(unsafe { self.buf.as_ptr().add(start) })
    }

    /// Trims unused whole pages.
    pub fn trim(&mut self) -> io::Result<()> {
        let keep = self.offset.next_multiple_of(self.page_size);
        if keep >= self.accessible {
            return Ok(());
        }

        self.buf.trim(keep, self.accessible - keep)?;
        self.accessible = keep;

        Ok(())
    }

    #[inline]
    #[must_use]
    pub const fn get_mark(&self) -> usize {
        self.offset
    }

    /// Rewinds back to a specific offset.
    ///
    /// # Safety
    /// - `mark <= offset`.
    /// - Nothing allocated after `mark` may be used again.
    #[inline]
    pub const unsafe fn rewind(&mut self, mark: usize) {
        self.offset = mark;
    }
}

// errors ==

#[derive(Debug, thiserror::Error)]
pub enum AllocError {
    #[error(transparent)]
    Io(#[from] io::Error),

    #[error("address computation overflowed")]
    AddressOverflow,

    #[error("out of reserved memory")]
    OutOfMemory,
}

// == errors
