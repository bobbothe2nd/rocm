/// Forward-declaration of opaque struct containing data used for the re-factorization interfaces.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct rocsolver_rfinfo_ {
    _unused: [u8; 0],
}
/// A handle to a structure containing matrix descriptors and metadata required to interact\nwith rocSPARSE when using the rocSOLVER refactorization functionality. It needs to be initialized\nwith \\ref rocsolver_create_rfinfo and destroyed with \\ref rocsolver_destroy_rfinfo.
pub type rocsolver_rfinfo = *mut rocsolver_rfinfo_;
impl rocsolver_rfinfo_mode_ {
    pub const rocsolver_rfinfo_mode_lu: rocsolver_rfinfo_mode_ = rocsolver_rfinfo_mode_(271);
    pub const rocsolver_rfinfo_mode_cholesky: rocsolver_rfinfo_mode_ = rocsolver_rfinfo_mode_(272);
}
#[repr(transparent)]
/// Used to specify the mode of the ``rfinfo`` struct required by the refactorization functionality.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsolver_rfinfo_mode_(pub ::core::ffi::c_int);
/// Used to specify the mode of the ``rfinfo`` struct required by the refactorization functionality.
pub use self::rocsolver_rfinfo_mode_ as rocsolver_rfinfo_mode;
impl rocsolver_alg_mode_ {
    pub const rocsolver_alg_mode_gpu: rocsolver_alg_mode_ = rocsolver_alg_mode_(291);
    /// Computations are performed on the CPU and GPU.
    pub const rocsolver_alg_mode_hybrid: rocsolver_alg_mode_ = rocsolver_alg_mode_(292);
    /// Nested functions use a mixture of hybrid and GPU-only modes.
    pub const rocsolver_alg_mode_mixed: rocsolver_alg_mode_ = rocsolver_alg_mode_(293);
    /// Use 1-stage bi/tri-diagonalization.
    pub const rocsolver_alg_mode_1stage: rocsolver_alg_mode_ = rocsolver_alg_mode_(294);
    /// Use 2-stage bi/tri-diagonalization.
    pub const rocsolver_alg_mode_2stage: rocsolver_alg_mode_ = rocsolver_alg_mode_(295);
    /// Automatically select the algorithm based on problem size.
    pub const rocsolver_alg_mode_auto: rocsolver_alg_mode_ = rocsolver_alg_mode_(296);
}
#[repr(transparent)]
/// Used by specific functions to specify the algorithm mode.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsolver_alg_mode_(pub ::core::ffi::c_int);
/// Used by specific functions to specify the algorithm mode.
pub use self::rocsolver_alg_mode_ as rocsolver_alg_mode;
impl rocsolver_norm_type_ {
    /// One-norm (maximum column sum).
    pub const rocsolver_norm_type_one: rocsolver_norm_type_ = rocsolver_norm_type_(301);
    /// Frobenius norm (square root of sum of squares).
    pub const rocsolver_norm_type_frobenius: rocsolver_norm_type_ = rocsolver_norm_type_(302);
    /// Infinity-norm (maximum row sum).
    pub const rocsolver_norm_type_infinity: rocsolver_norm_type_ = rocsolver_norm_type_(303);
    /// Maximum absolute value of any element.
    pub const rocsolver_norm_type_max: rocsolver_norm_type_ = rocsolver_norm_type_(304);
}
#[repr(transparent)]
/// Used to specify the type of matrix norm to compute.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsolver_norm_type_(pub ::core::ffi::c_int);
/// Used to specify the type of matrix norm to compute.
pub use self::rocsolver_norm_type_ as rocsolver_norm_type;
impl rocsolver_cholqr_shift_ {
    /// No shift is used (equivalent to sigma = 0).
    pub const rocsolver_cholqr_shift_none: rocsolver_cholqr_shift_ = rocsolver_cholqr_shift_(311);
    /// An optimal value of sigma is computed internally.
    pub const rocsolver_cholqr_shift_computed: rocsolver_cholqr_shift_ =
        rocsolver_cholqr_shift_(312);
    /// Sigma must be provided by the user.
    pub const rocsolver_cholqr_shift_provided: rocsolver_cholqr_shift_ =
        rocsolver_cholqr_shift_(313);
}
#[repr(transparent)]
/// Used by cholqr to specify the shift mode.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsolver_cholqr_shift_(pub ::core::ffi::c_int);
/// Used by cholqr to specify the shift mode.
pub use self::rocsolver_cholqr_shift_ as rocsolver_cholqr_shift;
impl rocsolver_function_ {
    pub const rocsolver_function_bdsqr: rocsolver_function_ = rocsolver_function_(401);
    /// Affected by bdsqr.
    pub const rocsolver_function_gesvd: rocsolver_function_ = rocsolver_function_(402);
    pub const rocsolver_function_sterf: rocsolver_function_ = rocsolver_function_(403);
    pub const rocsolver_function_steqr: rocsolver_function_ = rocsolver_function_(404);
    /// Affected by sterf and steqr.
    pub const rocsolver_function_syev_heev: rocsolver_function_ = rocsolver_function_(405);
    /// Affected by sterf and steqr. (Alias)
    pub const rocsolver_function_syev: rocsolver_function_ = rocsolver_function_(405);
    /// Affected by sterf and steqr. (Alias)
    pub const rocsolver_function_heev: rocsolver_function_ = rocsolver_function_(405);
    /// 1-stage vs 2-stage tridiagonalization.
    pub const rocsolver_function_sytrd_hetrd: rocsolver_function_ = rocsolver_function_(406);
    pub const rocsolver_function_sytrd: rocsolver_function_ = rocsolver_function_(406);
    pub const rocsolver_function_hetrd: rocsolver_function_ = rocsolver_function_(406);
}
#[repr(transparent)]
/// Used to specify a function with multiple supported algorithm modes.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsolver_function_(pub ::core::ffi::c_int);
/// Used to specify a function with multiple supported algorithm modes.
pub use self::rocsolver_function_ as rocsolver_function;
//
#[deprecated = "Use `rocblas_int`."]
pub type rocsolver_int = crate::rocblas::rocblas_int;
#[deprecated = "Use `rocblas_handle`."]
pub type rocsolver_handle = crate::rocblas::rocblas_handle;
#[deprecated = "Use `rocblas_storev`."]
pub type rocsolver_storev = crate::rocblas::rocblas_storev;
#[deprecated = "Use `rocblas_operation`."]
pub type rocsolver_operation = crate::rocblas::rocblas_operation;
#[deprecated = "Use `rocblas_fill`."]
pub type rocsolver_fill = crate::rocblas::rocblas_fill;
#[deprecated = "Use `rocblas_diagonal`."]
pub type rocsolver_diagonal = crate::rocblas::rocblas_diagonal;
#[deprecated = "Use `rocblas_side`."]
pub type rocsolver_side = crate::rocblas::rocblas_side;
#[deprecated = "Use `rocblas_status`."]
pub type rocsolver_status = crate::rocblas::rocblas_status;
