use kilo_alloc::RewindAlloc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const N: usize = 100_0000;
    let mut alloc = RewindAlloc::new_pages(100)?;

    let mark = alloc.get_mark();
    let ptr = alloc.allocate(N)?;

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
