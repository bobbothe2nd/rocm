#![allow(
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    unused_comparisons,
    clippy::too_many_arguments,
    clippy::missing_safety_doc,
    clippy::ptr_offset_with_cast,
    clippy::manual_div_ceil,
    clippy::useless_transmute
)]
#![cfg_attr(not(feature = "dynamic-loading"), no_std)]

pub mod platform;

#[cfg(all(feature = "hip", any(feature = "dynamic-loading", hip)))]
pub mod hip;
#[cfg(all(feature = "hiprtc", any(feature = "dynamic-loading", hiprtc)))]
pub mod hiprtc;

#[cfg(all(feature = "hipblas", any(feature = "dynamic-loading", hipblas)))]
pub mod hipblas;
#[cfg(all(feature = "hipblaslt", any(feature = "dynamic-loading", hipblaslt)))]
pub mod hipblaslt;
// #[cfg(all(feature = "hipdnn", any(feature = "dynamic-loading", hipdnn)))]
// pub mod hipdnn;
#[cfg(all(feature = "hipfft", any(feature = "dynamic-loading", hipfft)))]
pub mod hipfft;
#[cfg(all(feature = "hipfile", any(feature = "dynamic-loading", hipfile)))]
pub mod hipfile;
#[cfg(all(feature = "hiprand", any(feature = "dynamic-loading", hiprand)))]
pub mod hiprand;
#[cfg(all(feature = "hiptensor", any(feature = "dynamic-loading", hiptensor)))]
pub mod hiptensor;

#[cfg(all(feature = "rccl", any(feature = "dynamic-loading", rccl)))]
pub mod rccl;

#[cfg(all(feature = "rocblas", any(feature = "dynamic-loading", rocblas)))]
pub mod rocblas;
#[cfg(all(feature = "rocfft", any(feature = "dynamic-loading", rocfft)))]
pub mod rocfft;
#[cfg_attr(not(all(feature = "rocrand", any(feature = "dynamic-loading", rocrand))), doc(hidden))]
#[cfg(any(all(feature = "rocrand", any(feature = "dynamic-loading", rocrand)), all(feature = "hiprand", any(feature = "dynamic-loading", hiprand))))]
pub mod rocrand;
#[cfg(all(feature = "roctx", any(feature = "dynamic-loading", roctx)))]
pub mod roctx;

#[cfg(all(feature = "miopen", any(feature = "dynamic-loading", miopen)))]
pub mod miopen;

#[cfg(all(feature = "hip", feature = "dynamic-loading"))]
pub fn is_amdhip64_present() -> bool {
    hip::amdhip64::is_rocm_lib_present()
}

#[cfg(all(feature = "hiprtc", feature = "dynamic-loading"))]
pub fn is_hiprtc_present() -> bool {
    hiprtc::hiprtc::is_rocm_lib_present()
}

#[cfg(all(feature = "rocblas", feature = "dynamic-loading"))]
pub fn is_rocblas_present() -> bool {
    rocblas::rocblas::is_rocm_lib_present()
}

#[cfg(all(feature = "hipblas", feature = "dynamic-loading"))]
pub fn is_hipblas_present() -> bool {
    hipblas::hipblas::is_rocm_lib_present()
}

#[cfg(all(feature = "hipblaslt", feature = "dynamic-loading"))]
pub fn is_hipblaslt_present() -> bool {
    hipblaslt::hipblaslt::is_rocm_lib_present()
}

/*
#[cfg(all(feature = "hipdnn", feature = "dynamic-loading"))]
pub fn is_hipdnn_present() -> bool {
    hipdnn::hipdnn::is_rocm_lib_present()
}
*/

#[cfg(all(feature = "hiptensor", feature = "dynamic-loading"))]
pub fn is_hiptensor_present() -> bool {
    #[cfg(rocm_ver_since = "7.2")]
    {
        hiptensor::hiptensor::is_rocm_lib_present()
    }
    #[cfg(not(rocm_ver_since = "7.2"))]
    {
        false
    }
}

#[cfg(all(feature = "hipfft", feature = "dynamic-loading"))]
pub fn is_hipfft_present() -> bool {
    hipfft::hipfft::is_rocm_lib_present()
}

#[cfg(all(feature = "hiprand", feature = "dynamic-loading"))]
pub fn is_hiprand_present() -> bool {
    hiprand::hiprand::is_rocm_lib_present()
}

#[cfg(all(feature = "hipfile", feature = "dynamic-loading"))]
pub fn is_hipfile_present() -> bool {
    #[cfg(rocm_ver_since = "7.14")]
    {
        hipfile::hipfile::is_rocm_lib_present()
    }
    #[cfg(not(rocm_ver_since = "7.14"))]
    {
        false
    }
}

#[cfg(all(feature = "rocfft", feature = "dynamic-loading"))]
pub fn is_rocfft_present() -> bool {
    rocfft::rocfft::is_rocm_lib_present()
}

#[cfg(all(feature = "rocrand", feature = "dynamic-loading"))]
pub fn is_rocrand_present() -> bool {
    rocrand::rocrand::is_rocm_lib_present()
}

#[cfg(all(feature = "rccl", feature = "dynamic-loading"))]
pub fn is_rccl_present() -> bool {
    rccl::rccl::is_rocm_lib_present()
}

#[cfg(all(feature = "roctx", feature = "dynamic-loading"))]
pub fn is_roctx64_present() -> bool {
    roctx::roctx64::is_rocm_lib_present()
}

#[cfg(all(feature = "miopen", feature = "dynamic-loading"))]
pub fn is_miopen_present() -> bool {
    miopen::MIOpen::is_rocm_lib_present()
}

#[cfg(any(feature = "dynamic-loading", hip))]
rocm_include::doctest!(["hip"] readme: "../README.md");
