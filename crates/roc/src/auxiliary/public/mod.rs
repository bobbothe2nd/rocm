pub trait MapToErr<E> {
    fn map_to_err(self) -> Result<(), E>;
}

impl<E> MapToErr<E> for Result<(), E> {
    fn map_to_err(self) -> Self {
        self
    }
}

pub trait RocHandle {
    type Error;
}

/// The largest byte size a buffer can be for most non-ILP64 functions.
pub const BUF_MAX: usize = u32::MAX as usize;

macro_rules! is_lib_present {
    ($lib_cfg:ident,$lib_lit:literal,$dyn_func:path,$new_func:ident) => {
        #[cfg(feature = $lib_lit)]
        pub fn $new_func() -> bool {
            cfg_select! {
                feature = "dynamic-loading" => $dyn_func(),
                _ => cfg!($lib_cfg),
            }
        }
    };
}

is_lib_present!(hip, "hip", rocm_sys::is_amdhip64_present, is_hip_present);
is_lib_present!(
    hiprtc,
    "hiprtc",
    rocm_sys::is_hiprtc_present,
    is_hiprtc_present
);
// is_lib_present!(
// hipdnn,
// "hipdnn",
// rocm_sys::is_hipdnn_present,
// is_hipdnn_present
// );
is_lib_present!(
    hipblas,
    "hipblas",
    rocm_sys::is_hipblas_present,
    is_hipblas_present
);
is_lib_present!(
    hipblaslt,
    "hipblaslt",
    rocm_sys::is_hipblaslt_present,
    is_hipblaslt_present
);
is_lib_present!(
    hiprand,
    "hiprand",
    rocm_sys::is_hiprand_present,
    is_hiprand_present
);
is_lib_present!(
    hipsparse,
    "hipsparse",
    rocm_sys::is_hipsparse_present,
    is_hipsparse_present
);
is_lib_present!(
    hipsparselt,
    "hipsparselt",
    rocm_sys::is_hipsparselt_present,
    is_hipsparselt_present
);
is_lib_present!(
    hipsolver,
    "hipsolver",
    rocm_sys::is_hipsolver_present,
    is_hipsolver_present
);
is_lib_present!(
    hiptensor,
    "hiptensor",
    rocm_sys::is_hiptensor_present,
    is_hiptensor_present
);
is_lib_present!(
    hipfft,
    "hipfft",
    rocm_sys::is_hipfft_present,
    is_hipfft_present
);
is_lib_present!(
    hipfile,
    "hipfile",
    rocm_sys::is_hipfile_present,
    is_hipfile_present
);
// is_lib_present!(
    // rocalution,
    // "rocalution",
    // rocm_sys::is_rocalution_present,
    // is_rocalution_present
// );
is_lib_present!(
    rocblas,
    "rocblas",
    rocm_sys::is_rocblas_present,
    is_rocblas_present
);
is_lib_present!(
    rocfft,
    "rocfft",
    rocm_sys::is_rocfft_present,
    is_rocfft_present
);
is_lib_present!(
    rocrand,
    "rocrand",
    rocm_sys::is_rocrand_present,
    is_rocrand_present
);
is_lib_present!(
    rocsparse,
    "rocsparse",
    rocm_sys::is_rocsparse_present,
    is_rocsparse_present
);
is_lib_present!(
    rocsolver,
    "rocsolver",
    rocm_sys::is_rocsolver_present,
    is_rocsolver_present
);
is_lib_present!(
    roctx,
    "roctx",
    rocm_sys::is_roctx64_present,
    is_roctx_present
);
is_lib_present!(rccl, "rccl", rocm_sys::is_rccl_present, is_rccl_present);
is_lib_present!(
    miopen,
    "miopen",
    rocm_sys::is_miopen_present,
    is_miopen_present
);
