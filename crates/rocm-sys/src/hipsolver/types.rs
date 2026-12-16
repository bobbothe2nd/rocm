pub type hipsolverHandle_t = *mut ::core::ffi::c_void;
pub type hipsolverGesvdjInfo_t = *mut ::core::ffi::c_void;
pub type hipsolverSyevjInfo_t = *mut ::core::ffi::c_void;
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
