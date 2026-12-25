#![no_std]

mod alloc;
mod io;

pub use alloc::{AllocError, RewindAlloc};

pub mod wrapper;

// #[cfg(feature = "capi")]
pub mod capi;
