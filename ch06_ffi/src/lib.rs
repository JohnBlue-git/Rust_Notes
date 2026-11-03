//! Runnable companion code for the ch06 FFI README, in reading order:
//! the raw `extern "C"` mechanism, then `bindgen` over a real C library,
//! then `cxx` for a real C++ class.

pub mod c_bindgen;
pub mod cpp_bridge;
pub mod raw_extern_c;
