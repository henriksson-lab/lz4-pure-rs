//! The crate must not define the C library's symbol names by default: they
//! would replace a real C LZ4 linked or loaded in the same process.
#![cfg(not(feature = "c-abi"))]
#![allow(non_snake_case)]

// Stand-ins for a C LZ4 linked next to this crate. If the crate also exports
// these names, this test does not link.
#[no_mangle]
pub extern "C" fn LZ4_compressBound(_size: i32) -> i32 {
    -7
}

#[no_mangle]
pub extern "C" fn LZ4F_getVersion() -> u32 {
    7
}

#[test]
fn c_symbol_names_are_left_to_the_c_library() {
    extern "C" {
        #[link_name = "LZ4_compressBound"]
        fn c_bound(size: i32) -> i32;
        #[link_name = "LZ4F_getVersion"]
        fn c_version() -> u32;
    }
    assert_eq!(unsafe { c_bound(100) }, -7);
    assert_eq!(unsafe { c_version() }, 7);
    assert_eq!(lz4::block::compress_bound(100).unwrap(), 116);
    assert_eq!(lz4::liblz4::LZ4F_getVersion(), 100);

    let data = vec![42u8; 1000];
    let packed = lz4::block::compress(&data, None, true).unwrap();
    assert_eq!(lz4::block::decompress(&packed, None).unwrap(), data);
}
