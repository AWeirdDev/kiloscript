use std::alloc::Layout;

use kilo_alloc::RewindAlloc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const N: usize = 100_0000;
    let mut alloc = RewindAlloc::new_pages(4000)?;

    let mark = alloc.get_mark();
    alloc.allocate(Layout::new::<u8>())?;
    let ptr = alloc.allocate(Layout::new::<[u64; N]>())?;

    unsafe {
        ptr.write_bytes(69, N);
    }

    unsafe {
        alloc.rewind(mark);
    }

    alloc.trim()?;

    println!("everything worked fine!");
    Ok(())
}
