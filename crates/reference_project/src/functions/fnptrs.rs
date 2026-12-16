use crate::types::aliases::{FnPtrCharArray, FnPtru8u8};
use crate::types::arrays::CharArray;
use interoptopus::ffi;

#[ffi]
pub fn fnptr_1(callback: FnPtru8u8, x: u8) -> u8 {
    callback(x)
}

#[ffi]
pub fn fnptr_2(callback: FnPtrCharArray, x: CharArray) {
    callback(x)
}

#[ffi]
pub fn fnptr_bool(callback: extern "C" fn(ffi::Bool) -> ffi::Bool) -> ffi::Bool {
    callback(ffi::Bool::FALSE)
}

#[ffi]
pub fn fnptr_primitive_bool(callback: extern "C" fn(u32, bool) -> bool) -> bool {
    callback(42, false)
}
