#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::approx_constant)]
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::redundant_static_lifetimes)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::type_complexity)]
#![allow(
    suspicious_runtime_symbol_definitions,
    unpredictable_function_pointer_comparisons
)]
#![cfg(any(
    feature = "avcodec",
    feature = "avdevice",
    feature = "avfilter",
    feature = "avformat",
    feature = "avutil",
    feature = "swresample",
    feature = "swresample",
    feature = "swscale"
))]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[inline(always)]
#[cfg(feature = "avutil")]
pub unsafe fn av_make_q(num: std::ffi::c_int, den: std::ffi::c_int) -> AVRational {
    AVRational { num, den }
}

#[inline(always)]
#[cfg(feature = "avutil")]
pub const fn AVERROR(error: std::ffi::c_int) -> std::ffi::c_int {
    -error
}

#[cfg(feature = "avutil")]
pub const AVERROR_EOF: std::ffi::c_int = -(b'E' as std::ffi::c_int
    | (b'O' as std::ffi::c_int) << 8
    | (b'F' as std::ffi::c_int) << 16
    | (b' ' as std::ffi::c_int) << 24);
