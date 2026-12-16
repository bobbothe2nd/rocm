#[cfg(all(feature = "hip", feature = "dynamic-loading"))]
pub fn is_amdhip64_present() -> bool {
    crate::hip::amdhip64::is_rocm_lib_present()
}
#[cfg(all(feature = "hiprtc", feature = "dynamic-loading"))]
pub fn is_hiprtc_present() -> bool {
    crate::hiprtc::hiprtc::is_rocm_lib_present()
}

#[cfg(all(feature = "hipblas", feature = "dynamic-loading"))]
pub fn is_hipblas_present() -> bool {
    crate::hipblas::hipblas::is_rocm_lib_present()
}
#[cfg(all(feature = "hipblaslt", feature = "dynamic-loading"))]
pub fn is_hipblaslt_present() -> bool {
    crate::hipblaslt::hipblaslt::is_rocm_lib_present()
}
/*
#[cfg(all(feature = "hipdnn", feature = "dynamic-loading"))]
pub fn is_hipdnn_present() -> bool {
    crate::hipdnn::hipdnn::is_rocm_lib_present()
}
*/
#[cfg(all(feature = "hipfft", feature = "dynamic-loading"))]
pub fn is_hipfft_present() -> bool {
    crate::hipfft::hipfft::is_rocm_lib_present()
}
#[cfg(all(feature = "hipfile", feature = "dynamic-loading"))]
pub fn is_hipfile_present() -> bool {
    #[cfg(rocm_ver_since = "7.14")]
    {
        crate::hipfile::hipfile::is_rocm_lib_present()
    }
    #[cfg(not(rocm_ver_since = "7.14"))]
    {
        false
    }
}
#[cfg(all(feature = "hiprand", feature = "dynamic-loading"))]
pub fn is_hiprand_present() -> bool {
    crate::hiprand::hiprand::is_rocm_lib_present()
}
#[cfg(all(feature = "hipsolver", feature = "dynamic-loading"))]
pub fn is_hipsolver_present() -> bool {
    crate::hipsolver::hipsolver::is_rocm_lib_present()
}
#[cfg(all(feature = "hipsparse", feature = "dynamic-loading"))]
pub fn is_hipsparse_present() -> bool {
    crate::hipsparse::hipsparse::is_rocm_lib_present()
}
#[cfg(all(feature = "hipsparselt", feature = "dynamic-loading"))]
pub fn is_hipsparselt_present() -> bool {
    crate::hipsparselt::hipsparselt::is_rocm_lib_present()
}
#[cfg(all(feature = "hiptensor", feature = "dynamic-loading"))]
pub fn is_hiptensor_present() -> bool {
    #[cfg(rocm_ver_since = "7.2")]
    {
        crate::hiptensor::hiptensor::is_rocm_lib_present()
    }
    #[cfg(not(rocm_ver_since = "7.2"))]
    {
        false
    }
}

// #[cfg(all(feature = "rocalution", feature = "dynamic-loading"))]
// pub fn is_rocalution_present() -> bool {
//     crate::rocalution::rocalution::is_rocm_lib_present()
// }
#[cfg(all(feature = "rocblas", feature = "dynamic-loading"))]
pub fn is_rocblas_present() -> bool {
    crate::rocblas::rocblas::is_rocm_lib_present()
}
#[cfg(all(feature = "rocfft", feature = "dynamic-loading"))]
pub fn is_rocfft_present() -> bool {
    crate::rocfft::rocfft::is_rocm_lib_present()
}
#[cfg(all(feature = "rocrand", feature = "dynamic-loading"))]
pub fn is_rocrand_present() -> bool {
    crate::rocrand::rocrand::is_rocm_lib_present()
}
#[cfg(all(feature = "rocsolver", feature = "dynamic-loading"))]
pub fn is_rocsolver_present() -> bool {
    crate::rocsolver::rocsolver::is_rocm_lib_present()
}
#[cfg(all(feature = "rocsparse", feature = "dynamic-loading"))]
pub fn is_rocsparse_present() -> bool {
    crate::rocsparse::rocsparse::is_rocm_lib_present()
}
#[cfg(all(feature = "roctx", feature = "dynamic-loading"))]
pub fn is_roctx64_present() -> bool {
    crate::roctx::roctx64::is_rocm_lib_present()
}

#[cfg(all(feature = "rccl", feature = "dynamic-loading"))]
pub fn is_rccl_present() -> bool {
    crate::rccl::rccl::is_rocm_lib_present()
}

#[cfg(all(feature = "miopen", feature = "dynamic-loading"))]
pub fn is_miopen_present() -> bool {
    crate::miopen::MIOpen::is_rocm_lib_present()
}
