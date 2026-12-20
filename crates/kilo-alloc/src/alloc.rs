// use std::io;

// use crate::kalloc::get_page_size;

// /// Virtual memory allocator that rewinds checkpoints in LIFO order.
// pub struct UnsafeRewindAlloc {
//     buf: VirtualMemory,
// }

// impl UnsafeRewindAlloc {
//     pub fn new_pages(pages: usize) -> io::Result<Self> {
//         let map = memmap2::MmapOptions::new()
//             .len(get_page_size() * pages) // FIXME: check if overflows
//             .map_anon()?;
//         Ok(Self { buf: map })
//     }

//     fn grow(&mut self) {}
// }

// // FINALLY! This API is available on Rust 1.100.0+
// // I can finally stop staring at the docs page and admire its beauty
// unsafe impl std::alloc::Allocator for UnsafeRewindAlloc {
//     fn allocate(
//         &self,
//         layout: std::alloc::Layout,
//     ) -> Result<std::ptr::NonNull<[u8]>, std::alloc::AllocError> {
//     }

//     unsafe fn deallocate(
//         &self,
//         ptr: std::ptr::NonNull<u8>,
//         layout: std::alloc::Layout,
//     ) {
//     }
// }
