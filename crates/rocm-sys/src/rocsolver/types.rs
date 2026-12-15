impl rocblas_direct_ {
    /// Forward ordering.
    pub const rocblas_forward_direction: rocblas_direct_ = rocblas_direct_(171);
    /// Backward ordering.
    pub const rocblas_backward_direction: rocblas_direct_ = rocblas_direct_(172);
}
#[repr(transparent)]
/// Used to specify the order in which multiple Householder matrices or plane rotations are\napplied together (see the documentation for the specific routines for more details).
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_direct_(pub ::core::ffi::c_int);
/// Used to specify the order in which multiple Householder matrices or plane rotations are\napplied together (see the documentation for the specific routines for more details).
pub use self::rocblas_direct_ as rocblas_direct;
impl rocblas_storev_ {
    /// Householder vectors are stored in the columns of a matrix.
    pub const rocblas_column_wise: rocblas_storev_ = rocblas_storev_(181);
    /// Householder vectors are stored in the rows of a matrix.
    pub const rocblas_row_wise: rocblas_storev_ = rocblas_storev_(182);
}
#[repr(transparent)]
/// Used to specify how Householder vectors are stored in a matrix of\nvectors.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_storev_(pub ::core::ffi::c_int);
/// Used to specify how Householder vectors are stored in a matrix of\nvectors.
pub use self::rocblas_storev_ as rocblas_storev;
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
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocblas_handle {
    _unused: [u8; 0],
}
/// rocblas_handle is a structure holding the rocBLAS library context.\n It must be initialized using rocblas_create_handle(),\n and the returned handle must be passed\n to all subsequent library function calls.\n It should be destroyed at the end using rocblas_destroy_handle().
pub type rocblas_handle = *mut _rocblas_handle;
pub type rocblas_int = i32;
/// Stride between matrices or vectors in strided_batched functions
pub type rocblas_stride = i64;
/// Structure to represent an unsigned 16-bit integer type.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct rocblas_half {
    pub data: u16,
}
/// Struct to represent a complex number with single-precision real and imaginary parts.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct rocblas_float_complex {
    pub x: f32,
    pub y: f32,
}
/// Struct to represent a complex number with double-precision real and imaginary parts.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct rocblas_double_complex {
    pub x: f64,
    pub y: f64,
}
impl rocblas_operation_ {
    /// Operate with the matrix.
    pub const rocblas_operation_none: rocblas_operation_ = rocblas_operation_(111);
    /// Operate with the transpose of the matrix.
    pub const rocblas_operation_transpose: rocblas_operation_ = rocblas_operation_(112);
    pub const rocblas_operation_conjugate_transpose: rocblas_operation_ = rocblas_operation_(113);
}
#[repr(transparent)]
/// Used to specify whether the matrix is to be transposed or not.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_operation_(pub ::core::ffi::c_int);
/// Used to specify whether the matrix is to be transposed or not.
pub use self::rocblas_operation_ as rocblas_operation;
impl rocblas_fill_ {
    /// Upper triangle.
    pub const rocblas_fill_upper: rocblas_fill_ = rocblas_fill_(121);
    /// Lower triangle.
    pub const rocblas_fill_lower: rocblas_fill_ = rocblas_fill_(122);
    pub const rocblas_fill_full: rocblas_fill_ = rocblas_fill_(123);
}
#[repr(transparent)]
/// Used by the Hermitian, symmetric, and triangular matrix\n routines to specify whether the upper or lower triangle is being referenced.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_fill_(pub ::core::ffi::c_int);
/// Used by the Hermitian, symmetric, and triangular matrix\n routines to specify whether the upper or lower triangle is being referenced.
pub use self::rocblas_fill_ as rocblas_fill;
impl rocblas_diagonal_ {
    /// Non-unit triangular.
    pub const rocblas_diagonal_non_unit: rocblas_diagonal_ = rocblas_diagonal_(131);
    /// Unit triangular.
    pub const rocblas_diagonal_unit: rocblas_diagonal_ = rocblas_diagonal_(132);
}
#[repr(transparent)]
/// Used by the triangular matrix routines to specify whether the\n matrix is unit triangular.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_diagonal_(pub ::core::ffi::c_int);
/// Used by the triangular matrix routines to specify whether the\n matrix is unit triangular.
pub use self::rocblas_diagonal_ as rocblas_diagonal;
impl rocblas_side_ {
    /// Multiply general matrix by symmetric,\nHermitian, or triangular matrix on the left.
    pub const rocblas_side_left: rocblas_side_ = rocblas_side_(141);
    /// Multiply general matrix by symmetric,\nHermitian, or triangular matrix on the right.
    pub const rocblas_side_right: rocblas_side_ = rocblas_side_(142);
    pub const rocblas_side_both: rocblas_side_ = rocblas_side_(143);
}
#[repr(transparent)]
/// Indicates the side matrix A is located on, relative to matrix B, during multiplication.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_side_(pub ::core::ffi::c_int);
/// Indicates the side matrix A is located on, relative to matrix B, during multiplication.
pub use self::rocblas_side_ as rocblas_side;
impl rocblas_status_ {
    /// Success.
    pub const rocblas_status_success: rocblas_status_ = rocblas_status_(0);
    /// Handle is uninitialized, invalid, or null.
    pub const rocblas_status_invalid_handle: rocblas_status_ = rocblas_status_(1);
    /// Function is not implemented.
    pub const rocblas_status_not_implemented: rocblas_status_ = rocblas_status_(2);
    /// Invalid pointer argument.
    pub const rocblas_status_invalid_pointer: rocblas_status_ = rocblas_status_(3);
    /// Invalid size argument.
    pub const rocblas_status_invalid_size: rocblas_status_ = rocblas_status_(4);
    /// Failed internal memory allocation, copy, or dealloc.
    pub const rocblas_status_memory_error: rocblas_status_ = rocblas_status_(5);
    /// Other internal library failure.
    pub const rocblas_status_internal_error: rocblas_status_ = rocblas_status_(6);
    /// Performance degraded due to low device memory.
    pub const rocblas_status_perf_degraded: rocblas_status_ = rocblas_status_(7);
    /// Unmatched start/stop size query.
    pub const rocblas_status_size_query_mismatch: rocblas_status_ = rocblas_status_(8);
    /// Queried device memory size increased.
    pub const rocblas_status_size_increased: rocblas_status_ = rocblas_status_(9);
    /// Queried device memory size unchanged.
    pub const rocblas_status_size_unchanged: rocblas_status_ = rocblas_status_(10);
    /// Passed argument not valid.
    pub const rocblas_status_invalid_value: rocblas_status_ = rocblas_status_(11);
    /// Nothing preventing function from proceeding.
    pub const rocblas_status_continue: rocblas_status_ = rocblas_status_(12);
    pub const rocblas_status_check_numerics_fail: rocblas_status_ = rocblas_status_(13);
    pub const rocblas_status_excluded_from_build: rocblas_status_ = rocblas_status_(14);
    pub const rocblas_status_arch_mismatch: rocblas_status_ = rocblas_status_(15);
}
#[repr(transparent)]
/// rocBLAS status codes definition.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_status_(pub ::core::ffi::c_int);
/// rocBLAS status codes definition.
pub use self::rocblas_status_ as rocblas_status;
impl rocblas_layer_mode_ {
    /// No logging will take place.
    pub const rocblas_layer_mode_none: rocblas_layer_mode_ = rocblas_layer_mode_(0);
    /// A line containing the function name and value of arguments passed is printed with each rocBLAS function call.
    pub const rocblas_layer_mode_log_trace: rocblas_layer_mode_ = rocblas_layer_mode_(1);
    /// Outputs a line each time a rocBLAS function is called. This line can be used with rocblas-bench to make the same call again.
    pub const rocblas_layer_mode_log_bench: rocblas_layer_mode_ = rocblas_layer_mode_(2);
    /// Outputs a YAML description of each rocBLAS function called, along with its arguments and number of times it was called.
    pub const rocblas_layer_mode_log_profile: rocblas_layer_mode_ = rocblas_layer_mode_(4);
    /// Outputs to the same stream as trace logging with limited internal API details, such as the GEMM backend that was used.
    pub const rocblas_layer_mode_log_internal: rocblas_layer_mode_ = rocblas_layer_mode_(8);
}
#[repr(transparent)]
/// Indicates whether the layer is active by means of a bitmask.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_layer_mode_(pub ::core::ffi::c_int);
/// Indicates whether the layer is active by means of a bitmask.
pub use self::rocblas_layer_mode_ as rocblas_layer_mode;
pub type rocsolver_int = rocblas_int;
pub type rocsolver_stride = rocblas_stride;
/// Struct to represent a complex number with single-precision real and imaginary parts.
pub type rocsolver_float_complex = rocblas_float_complex;
/// Struct to represent a complex number with double-precision real and imaginary parts.
pub type rocsolver_double_complex = rocblas_double_complex;
/// Structure to represent an unsigned 16-bit integer type.
pub type rocsolver_half = rocblas_half;
pub type rocsolver_handle = rocblas_handle;
/// Used by the triangular matrix routines to specify whether the\n matrix is unit triangular.
pub use self::rocblas_diagonal as rocsolver_diagonal;
/// Used to specify the order in which multiple Householder matrices or plane rotations are\napplied together (see the documentation for the specific routines for more details).
pub use self::rocblas_direct as rocsolver_direction;
/// Used by the Hermitian, symmetric, and triangular matrix\n routines to specify whether the upper or lower triangle is being referenced.
pub use self::rocblas_fill as rocsolver_fill;
/// Indicates whether the layer is active by means of a bitmask.
pub use self::rocblas_layer_mode as rocsolver_layer_mode;
/// Used to specify whether the matrix is to be transposed or not.
pub use self::rocblas_operation as rocsolver_operation;
/// Indicates the side matrix A is located on, relative to matrix B, during multiplication.
pub use self::rocblas_side as rocsolver_side;
/// rocBLAS status codes definition.
pub use self::rocblas_status as rocsolver_status;
/// Used to specify how Householder vectors are stored in a matrix of\nvectors.
pub use self::rocblas_storev as rocsolver_storev;
