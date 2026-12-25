// Keep fonts and compressed artwork in the native executable.
static FILES: [&[u8]; 10] = [
    include_bytes!("../art/fonts/OpenSans-SemiBold.ttf"),
    include_bytes!("../art/fonts/OpenSans-CondensedExtraBold.ttf"),
    include_bytes!("../art/fonts/LiberationMono-Regular.ttf"),
    include_bytes!(concat!(env!("OUT_DIR"), "/hero.webp")),
    include_bytes!(concat!(env!("OUT_DIR"), "/kit.webp")),
    include_bytes!(concat!(env!("OUT_DIR"), "/surfaces.webp")),
    include_bytes!(concat!(env!("OUT_DIR"), "/districts.webp")),
    include_bytes!(concat!(env!("OUT_DIR"), "/wild.webp")),
    include_bytes!(concat!(env!("OUT_DIR"), "/ironworks.webp")),
    include_bytes!(concat!(env!("OUT_DIR"), "/masonry.webp")),
];
#[unsafe(no_mangle)]
unsafe extern "C" fn bundle(index: usize, size: *mut usize) -> *const u8 {
    let bytes = FILES[index];
    unsafe { *size = bytes.len() };
    bytes.as_ptr()
}
