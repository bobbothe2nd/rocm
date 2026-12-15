pub type hipsolverHandle_t = *mut ::core::ffi::c_void;
pub type hipsolverGesvdjInfo_t = *mut ::core::ffi::c_void;
pub type hipsolverSyevjInfo_t = *mut ::core::ffi::c_void;
impl hipsolverStatus_t {
    pub const HIPSOLVER_STATUS_SUCCESS: hipsolverStatus_t = hipsolverStatus_t(0);
    pub const HIPSOLVER_STATUS_NOT_INITIALIZED: hipsolverStatus_t = hipsolverStatus_t(1);
    pub const HIPSOLVER_STATUS_ALLOC_FAILED: hipsolverStatus_t = hipsolverStatus_t(2);
    pub const HIPSOLVER_STATUS_INVALID_VALUE: hipsolverStatus_t = hipsolverStatus_t(3);
    pub const HIPSOLVER_STATUS_MAPPING_ERROR: hipsolverStatus_t = hipsolverStatus_t(4);
    pub const HIPSOLVER_STATUS_EXECUTION_FAILED: hipsolverStatus_t = hipsolverStatus_t(5);
    pub const HIPSOLVER_STATUS_INTERNAL_ERROR: hipsolverStatus_t = hipsolverStatus_t(6);
    pub const HIPSOLVER_STATUS_NOT_SUPPORTED: hipsolverStatus_t = hipsolverStatus_t(7);
    pub const HIPSOLVER_STATUS_ARCH_MISMATCH: hipsolverStatus_t = hipsolverStatus_t(8);
    pub const HIPSOLVER_STATUS_HANDLE_IS_NULLPTR: hipsolverStatus_t = hipsolverStatus_t(9);
    pub const HIPSOLVER_STATUS_INVALID_ENUM: hipsolverStatus_t = hipsolverStatus_t(10);
    pub const HIPSOLVER_STATUS_UNKNOWN: hipsolverStatus_t = hipsolverStatus_t(11);
    pub const HIPSOLVER_STATUS_ZERO_PIVOT: hipsolverStatus_t = hipsolverStatus_t(12);
    pub const HIPSOLVER_STATUS_MATRIX_TYPE_NOT_SUPPORTED: hipsolverStatus_t = hipsolverStatus_t(13);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverStatus_t(pub ::core::ffi::c_int);
impl hipblasOperation_t {
    ///<  Operate with the matrix.
    pub const HIPBLAS_OP_N: hipblasOperation_t = hipblasOperation_t(111);
    ///<  Operate with the transpose of the matrix.
    pub const HIPBLAS_OP_T: hipblasOperation_t = hipblasOperation_t(112);
    ///< Operate with the conjugate transpose of the matrix.
    pub const HIPBLAS_OP_C: hipblasOperation_t = hipblasOperation_t(113);
}
#[repr(transparent)]
/// Used to specify whether the matrix is to be transposed or not.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipblasOperation_t(pub ::core::ffi::c_int);
impl hipblasFillMode_t {
    ///<  Upper triangle
    pub const HIPBLAS_FILL_MODE_UPPER: hipblasFillMode_t = hipblasFillMode_t(121);
    ///<  Lower triangle
    pub const HIPBLAS_FILL_MODE_LOWER: hipblasFillMode_t = hipblasFillMode_t(122);
    pub const HIPBLAS_FILL_MODE_FULL: hipblasFillMode_t = hipblasFillMode_t(123);
}
#[repr(transparent)]
/// Used by the Hermitian, symmetric and triangular matrix routines to specify whether the upper or lower triangle is being referenced.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipblasFillMode_t(pub ::core::ffi::c_int);
impl hipblasDiagType_t {
    ///<  Non-unit triangular.
    pub const HIPBLAS_DIAG_NON_UNIT: hipblasDiagType_t = hipblasDiagType_t(131);
    ///<  Unit triangular.
    pub const HIPBLAS_DIAG_UNIT: hipblasDiagType_t = hipblasDiagType_t(132);
}
#[repr(transparent)]
/// It is used by the triangular matrix routines to specify whether the matrix is unit triangular.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipblasDiagType_t(pub ::core::ffi::c_int);
impl hipblasSideMode_t {
    pub const HIPBLAS_SIDE_LEFT: hipblasSideMode_t = hipblasSideMode_t(141);
    pub const HIPBLAS_SIDE_RIGHT: hipblasSideMode_t = hipblasSideMode_t(142);
    pub const HIPBLAS_SIDE_BOTH: hipblasSideMode_t = hipblasSideMode_t(143);
}
#[repr(transparent)]
/// Indicates the side matrix A is located relative to matrix B during multiplication.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipblasSideMode_t(pub ::core::ffi::c_int);
impl hipsolverEigMode_t {
    pub const HIPSOLVER_EIG_MODE_NOVECTOR: hipsolverEigMode_t = hipsolverEigMode_t(201);
    pub const HIPSOLVER_EIG_MODE_VECTOR: hipsolverEigMode_t = hipsolverEigMode_t(202);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverEigMode_t(pub ::core::ffi::c_int);
impl hipsolverEigType_t {
    pub const HIPSOLVER_EIG_TYPE_1: hipsolverEigType_t = hipsolverEigType_t(211);
    pub const HIPSOLVER_EIG_TYPE_2: hipsolverEigType_t = hipsolverEigType_t(212);
    pub const HIPSOLVER_EIG_TYPE_3: hipsolverEigType_t = hipsolverEigType_t(213);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverEigType_t(pub ::core::ffi::c_int);
impl hipsolverEigRange_t {
    pub const HIPSOLVER_EIG_RANGE_ALL: hipsolverEigRange_t = hipsolverEigRange_t(221);
    pub const HIPSOLVER_EIG_RANGE_V: hipsolverEigRange_t = hipsolverEigRange_t(222);
    pub const HIPSOLVER_EIG_RANGE_I: hipsolverEigRange_t = hipsolverEigRange_t(223);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverEigRange_t(pub ::core::ffi::c_int);
impl hipsolverDeterministicMode_t {
    pub const HIPSOLVER_DETERMINISTIC_RESULTS: hipsolverDeterministicMode_t =
        hipsolverDeterministicMode_t(241);
    pub const HIPSOLVER_ALLOW_NON_DETERMINISTIC_RESULTS: hipsolverDeterministicMode_t =
        hipsolverDeterministicMode_t(242);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverDeterministicMode_t(pub ::core::ffi::c_int);
impl hipsolverDirectMode_t {
    pub const HIPBLAS_DIRECT_FORWARD: hipsolverDirectMode_t = hipsolverDirectMode_t(251);
    pub const HIPBLAS_DIRECT_BACKWARD: hipsolverDirectMode_t = hipsolverDirectMode_t(252);
    pub const HIPSOLVER_DIRECT_FORWARD: hipsolverDirectMode_t = hipsolverDirectMode_t(251);
    pub const HIPSOLVER_DIRECT_BACKWARD: hipsolverDirectMode_t = hipsolverDirectMode_t(252);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverDirectMode_t(pub ::core::ffi::c_int);
impl hipsolverStorevMode_t {
    pub const HIPBLAS_STOREV_COLUMNWISE: hipsolverStorevMode_t = hipsolverStorevMode_t(261);
    pub const HIPBLAS_STOREV_ROWWISE: hipsolverStorevMode_t = hipsolverStorevMode_t(262);
    pub const HIPSOLVER_STOREV_COLUMNWISE: hipsolverStorevMode_t = hipsolverStorevMode_t(261);
    pub const HIPSOLVER_STOREV_ROWWISE: hipsolverStorevMode_t = hipsolverStorevMode_t(262);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverStorevMode_t(pub ::core::ffi::c_int);
/// Alias of hipblasDiagType_t. HIPSOLVER_DIAG_NON_UNIT and HIPSOLVER_DIAG_UNIT\n  are provided as equivalents to HIPBLAS_DIAG_NON_UNIT and HIPBLAS_DIAG_UNIT.
pub use self::hipblasDiagType_t as hipsolverDiagType_t;
/// Alias of hipblasFillMode_t. HIPSOLVER_FILL_MODE_UPPER and HIPSOLVER_FILL_MODE_LOWER\n  are provided as equivalents to HIPBLAS_FILL_MODE_UPPER and HIPBLAS_FILL_MODE_LOWER.
pub use self::hipblasFillMode_t as hipsolverFillMode_t;
/// Alias of hipblasOperation_t. HIPSOLVER_OP_N, HIPSOLVER_OP_T, and HIPSOLVER_OP_C\n  are provided as equivalents to HIPBLAS_OP_N, HIPBLAS_OP_T, and HIPBLAS_OP_C.
pub use self::hipblasOperation_t as hipsolverOperation_t;
/// Alias of hipblasSideMode_t. HIPSOLVER_SIDE_LEFT and HIPSOLVER_SIDE_RIGHT\n  are provided as equivalents to HIPBLAS_SIDE_LEFT and HIPBLAS_SIDE_RIGHT.
pub use self::hipblasSideMode_t as hipsolverSideMode_t;
/// Provided for convenience when porting code from cuSOLVER.
pub type hipsolverDnHandle_t = hipsolverHandle_t;
pub type hipsolverDnParams_t = *mut ::core::ffi::c_void;
impl hipsolverAlgMode_t {
    pub const HIPSOLVER_ALG_0: hipsolverAlgMode_t = hipsolverAlgMode_t(231);
    pub const HIPSOLVER_ALG_1: hipsolverAlgMode_t = hipsolverAlgMode_t(232);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverAlgMode_t(pub ::core::ffi::c_int);
impl hipsolverDnFunction_t {
    pub const HIPSOLVERDN_GETRF: hipsolverDnFunction_t = hipsolverDnFunction_t(0);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverDnFunction_t(pub ::core::ffi::c_int);
pub type hipsolverRfHandle_t = *mut ::core::ffi::c_void;
impl hipsolverRfFactorization_t {
    pub const HIPSOLVERRF_FACTORIZATION_ALG0: hipsolverRfFactorization_t =
        hipsolverRfFactorization_t(0);
    pub const HIPSOLVERRF_FACTORIZATION_ALG1: hipsolverRfFactorization_t =
        hipsolverRfFactorization_t(1);
    pub const HIPSOLVERRF_FACTORIZATION_ALG2: hipsolverRfFactorization_t =
        hipsolverRfFactorization_t(2);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverRfFactorization_t(pub ::core::ffi::c_int);
impl hipsolverRfMatrixFormat_t {
    pub const HIPSOLVERRF_MATRIX_FORMAT_CSR: hipsolverRfMatrixFormat_t =
        hipsolverRfMatrixFormat_t(0);
    pub const HIPSOLVERRF_MATRIX_FORMAT_CSC: hipsolverRfMatrixFormat_t =
        hipsolverRfMatrixFormat_t(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverRfMatrixFormat_t(pub ::core::ffi::c_int);
impl hipsolverRfNumericBoostReport_t {
    pub const HIPSOLVERRF_NUMERIC_BOOST_NOT_USED: hipsolverRfNumericBoostReport_t =
        hipsolverRfNumericBoostReport_t(0);
    pub const HIPSOLVERRF_NUMERIC_BOOST_USED: hipsolverRfNumericBoostReport_t =
        hipsolverRfNumericBoostReport_t(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverRfNumericBoostReport_t(pub ::core::ffi::c_int);
impl hipsolverRfResetValuesFastMode_t {
    pub const HIPSOLVERRF_RESET_VALUES_FAST_MODE_OFF: hipsolverRfResetValuesFastMode_t =
        hipsolverRfResetValuesFastMode_t(0);
    pub const HIPSOLVERRF_RESET_VALUES_FAST_MODE_ON: hipsolverRfResetValuesFastMode_t =
        hipsolverRfResetValuesFastMode_t(1);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverRfResetValuesFastMode_t(pub ::core::ffi::c_int);
impl hipsolverRfTriangularSolve_t {
    pub const HIPSOLVERRF_TRIANGULAR_SOLVE_ALG1: hipsolverRfTriangularSolve_t =
        hipsolverRfTriangularSolve_t(1);
    pub const HIPSOLVERRF_TRIANGULAR_SOLVE_ALG2: hipsolverRfTriangularSolve_t =
        hipsolverRfTriangularSolve_t(2);
    pub const HIPSOLVERRF_TRIANGULAR_SOLVE_ALG3: hipsolverRfTriangularSolve_t =
        hipsolverRfTriangularSolve_t(3);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverRfTriangularSolve_t(pub ::core::ffi::c_int);
impl hipsolverRfUnitDiagonal_t {
    pub const HIPSOLVERRF_UNIT_DIAGONAL_STORED_L: hipsolverRfUnitDiagonal_t =
        hipsolverRfUnitDiagonal_t(0);
    pub const HIPSOLVERRF_UNIT_DIAGONAL_STORED_U: hipsolverRfUnitDiagonal_t =
        hipsolverRfUnitDiagonal_t(1);
    pub const HIPSOLVERRF_UNIT_DIAGONAL_ASSUMED_L: hipsolverRfUnitDiagonal_t =
        hipsolverRfUnitDiagonal_t(2);
    pub const HIPSOLVERRF_UNIT_DIAGONAL_ASSUMED_U: hipsolverRfUnitDiagonal_t =
        hipsolverRfUnitDiagonal_t(3);
}
#[repr(transparent)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsolverRfUnitDiagonal_t(pub ::core::ffi::c_int);
pub type hipsolverSpHandle_t = *mut ::core::ffi::c_void;
