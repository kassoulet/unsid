#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

pub use std::os::raw::{c_char, c_int, c_uint};

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
