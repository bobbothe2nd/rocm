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
#[cfg(all(feature = "hipsolver", any(feature = "dynamic-loading", hipsolver)))]
pub mod hipsolver;
#[cfg(all(feature = "hipsparse", any(feature = "dynamic-loading", hipsparse)))]
pub mod hipsparse;
#[cfg(all(feature = "hipsparselt", any(feature = "dynamic-loading", hipsparselt)))]
pub mod hipsparselt;
#[cfg(all(feature = "hiptensor", any(feature = "dynamic-loading", hiptensor)))]
pub mod hiptensor;

// #[cfg(all(feature = "rocalution", any(feature = "dynamic-loading", rocalution)))]
// pub mod rocalution;
#[cfg(all(feature = "rocblas", any(feature = "dynamic-loading", rocblas)))]
pub mod rocblas;
#[cfg(all(feature = "rocfft", any(feature = "dynamic-loading", rocfft)))]
pub mod rocfft;
#[cfg_attr(
    not(all(feature = "rocrand", any(feature = "dynamic-loading", rocrand))),
    doc(hidden)
)]
#[cfg(any(
    all(feature = "rocrand", any(feature = "dynamic-loading", rocrand)),
    all(feature = "hiprand", any(feature = "dynamic-loading", hiprand))
))]
pub mod rocrand;
#[cfg(all(feature = "rocsolver", any(feature = "dynamic-loading", rocsolver)))]
pub mod rocsolver;
#[cfg(all(feature = "rocsparse", any(feature = "dynamic-loading", rocsparse)))]
pub mod rocsparse;
#[cfg(all(feature = "roctx", any(feature = "dynamic-loading", roctx)))]
pub mod roctx;

#[cfg(all(feature = "rccl", any(feature = "dynamic-loading", rccl)))]
pub mod rccl;

#[cfg(all(feature = "miopen", any(feature = "dynamic-loading", miopen)))]
pub mod miopen;

#[cfg(any(feature = "dynamic-loading", hip))]
rocm_include::doctest!(["hip"] readme: "../README.md");
