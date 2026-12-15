#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipsparseBfloat16 {
    pub data: u16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipsparseBfloat16_public {
    pub data: u16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipsparseFloat16 {
    pub data: u16,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipsparseFloat16_public {
    pub data: u16,
}
/// Handle to the hipSPARSE library context queue.
///
/// # Details
///
/// The hipSPARSE handle is a structure holding the hipSPARSE library context. It must
/// be initialized using `hipsparseCreate()`, and the returned handle must be passed to all
/// subsequent library function calls. It should be destroyed at the end using
/// `hipsparseDestroy()`.
pub type hipsparseHandle_t = *mut ::core::ffi::c_void;
/// Descriptor of the matrix.
///
/// # Details
///
/// The hipSPARSE matrix descriptor is a structure holding all properties of a matrix.
/// It must be initialized using `hipsparseCreateMatDescr()`, and the returned descriptor
/// must be passed to all subsequent library calls that involve the matrix. It should be
/// destroyed at the end using `hipsparseDestroyMatDescr()`.
pub type hipsparseMatDescr_t = *mut ::core::ffi::c_void;
/// HYB matrix storage format.
///
/// # Details
///
/// The hipSPARSE HYB matrix structure holds the HYB matrix. It must be initialized using
/// `hipsparseCreateHybMat()`, and the returned HYB matrix must be passed to all subsequent
/// library calls that involve the matrix. It should be destroyed at the end using
/// `hipsparseDestroyHybMat()`.
pub type hipsparseHybMat_t = *mut ::core::ffi::c_void;
/// Pointer type to opaque structure holding coloring info.
///
/// # Details
///
/// The hipSPARSE ColorInfo structure holds the coloring information. It must be
/// initialized using `hipsparseCreateColorInfo()`, and the returned structure must be
/// passed to all subsequent library calls that involve the coloring. It should be
/// destroyed at the end using `hipsparseDestroyColorInfo()`.
pub type hipsparseColorInfo_t = *mut ::core::ffi::c_void;
impl hipsparseStatus_t {
    /// Function succeeded
    pub const HIPSPARSE_STATUS_SUCCESS: hipsparseStatus_t = hipsparseStatus_t(0);
    /// hipSPARSE was not initialized
    pub const HIPSPARSE_STATUS_NOT_INITIALIZED: hipsparseStatus_t = hipsparseStatus_t(1);
    /// Resource allocation failed
    pub const HIPSPARSE_STATUS_ALLOC_FAILED: hipsparseStatus_t = hipsparseStatus_t(2);
    /// Unsupported value was passed to the function
    pub const HIPSPARSE_STATUS_INVALID_VALUE: hipsparseStatus_t = hipsparseStatus_t(3);
    /// Device architecture not supported
    pub const HIPSPARSE_STATUS_ARCH_MISMATCH: hipsparseStatus_t = hipsparseStatus_t(4);
    /// Access to GPU memory space failed
    pub const HIPSPARSE_STATUS_MAPPING_ERROR: hipsparseStatus_t = hipsparseStatus_t(5);
    /// GPU program failed to execute
    pub const HIPSPARSE_STATUS_EXECUTION_FAILED: hipsparseStatus_t = hipsparseStatus_t(6);
    /// An internal hipSPARSE operation failed
    pub const HIPSPARSE_STATUS_INTERNAL_ERROR: hipsparseStatus_t = hipsparseStatus_t(7);
    /// Matrix type not supported
    pub const HIPSPARSE_STATUS_MATRIX_TYPE_NOT_SUPPORTED: hipsparseStatus_t = hipsparseStatus_t(8);
    /// Zero pivot was computed
    pub const HIPSPARSE_STATUS_ZERO_PIVOT: hipsparseStatus_t = hipsparseStatus_t(9);
    /// Operation is not supported
    pub const HIPSPARSE_STATUS_NOT_SUPPORTED: hipsparseStatus_t = hipsparseStatus_t(10);
    /// Resources are insufficient
    pub const HIPSPARSE_STATUS_INSUFFICIENT_RESOURCES: hipsparseStatus_t = hipsparseStatus_t(11);
}
#[repr(transparent)]
/// List of hipSPARSE status code definitions.
///
/// # Details
///
/// This is a list of the `hipsparseStatus_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseStatus_t(pub ::core::ffi::c_int);
impl hipsparsePointerMode_t {
    /// Scalar pointers are in host memory
    pub const HIPSPARSE_POINTER_MODE_HOST: hipsparsePointerMode_t = hipsparsePointerMode_t(0);
    /// Scalar pointers are in device memory
    pub const HIPSPARSE_POINTER_MODE_DEVICE: hipsparsePointerMode_t = hipsparsePointerMode_t(1);
}
#[repr(transparent)]
/// Indicates whether the pointer is a device pointer or host pointer.
///
/// # Details
///
/// The `hipsparsePointerMode_t` indicates whether scalar values are passed by
/// reference on the host or device. The `hipsparsePointerMode_t` can be changed by
/// `hipsparseSetPointerMode()`. The current pointer mode can be obtained by
/// `hipsparseGetPointerMode()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparsePointerMode_t(pub ::core::ffi::c_int);
impl hipsparseAction_t {
    /// Operate only on indices
    pub const HIPSPARSE_ACTION_SYMBOLIC: hipsparseAction_t = hipsparseAction_t(0);
    /// Operate on data and indices
    pub const HIPSPARSE_ACTION_NUMERIC: hipsparseAction_t = hipsparseAction_t(1);
}
#[repr(transparent)]
/// Specify where the operation is performed.
///
/// # Details
///
/// The `hipsparseAction_t` indicates whether the operation is performed on the full
/// matrix or only on the sparsity pattern of the matrix.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseAction_t(pub ::core::ffi::c_int);
impl hipsparseMatrixType_t {
    /// General matrix type
    pub const HIPSPARSE_MATRIX_TYPE_GENERAL: hipsparseMatrixType_t = hipsparseMatrixType_t(0);
    /// Symmetric matrix type
    pub const HIPSPARSE_MATRIX_TYPE_SYMMETRIC: hipsparseMatrixType_t = hipsparseMatrixType_t(1);
    /// Hermitian matrix type
    pub const HIPSPARSE_MATRIX_TYPE_HERMITIAN: hipsparseMatrixType_t = hipsparseMatrixType_t(2);
    /// Triangular matrix type
    pub const HIPSPARSE_MATRIX_TYPE_TRIANGULAR: hipsparseMatrixType_t = hipsparseMatrixType_t(3);
}
#[repr(transparent)]
/// Specify the matrix type.
///
/// # Details
///
/// The `hipsparseMatrixType_t` indices the type of a matrix. For a given
/// `hipsparseMatDescr_t`, the `hipsparseMatrixType_t` can be set using
/// `hipsparseSetMatType()`. The current `hipsparseMatrixType_t` of a matrix can be
/// obtained by `hipsparseGetMatType()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseMatrixType_t(pub ::core::ffi::c_int);
impl hipsparseFillMode_t {
    /// Lower triangular part is stored
    pub const HIPSPARSE_FILL_MODE_LOWER: hipsparseFillMode_t = hipsparseFillMode_t(0);
    /// Upper triangular part is stored
    pub const HIPSPARSE_FILL_MODE_UPPER: hipsparseFillMode_t = hipsparseFillMode_t(1);
}
#[repr(transparent)]
/// Specify the matrix fill mode.
///
/// # Details
///
/// The `hipsparseFillMode_t` indicates whether the lower or the upper part is stored
/// in a sparse triangular matrix. For a given `hipsparseMatDescr_t`, the
/// `hipsparseFillMode_t` can be set using `hipsparseSetMatFillMode()`. The current
/// `hipsparseFillMode_t` of a matrix can be obtained by `hipsparseGetMatFillMode()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseFillMode_t(pub ::core::ffi::c_int);
impl hipsparseDiagType_t {
    /// Diagonal entries are non-unity
    pub const HIPSPARSE_DIAG_TYPE_NON_UNIT: hipsparseDiagType_t = hipsparseDiagType_t(0);
    /// Diagonal entries are unity
    pub const HIPSPARSE_DIAG_TYPE_UNIT: hipsparseDiagType_t = hipsparseDiagType_t(1);
}
#[repr(transparent)]
/// Indicates if the diagonal entries are unity.
///
/// # Details
///
/// The `hipsparseDiagType_t` indicates whether the diagonal entries of a matrix are
/// unity or not. If `HIPSPARSE_DIAG_TYPE_UNIT` is specified, all present diagonal
/// values will be ignored. For a given `hipsparseMatDescr_t`, the
/// `hipsparseDiagType_t` can be set using `hipsparseSetMatDiagType()`. The current
/// `hipsparseDiagType_t` of a matrix can be obtained by `hipsparseGetMatDiagType()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseDiagType_t(pub ::core::ffi::c_int);
impl hipsparseIndexBase_t {
    /// Zero-based indexing
    pub const HIPSPARSE_INDEX_BASE_ZERO: hipsparseIndexBase_t = hipsparseIndexBase_t(0);
    /// One-based indexing
    pub const HIPSPARSE_INDEX_BASE_ONE: hipsparseIndexBase_t = hipsparseIndexBase_t(1);
}
#[repr(transparent)]
/// Specify the matrix index base.
///
/// # Details
///
/// The `hipsparseIndexBase_t` indicates the index base of the indices. For a
/// given `hipsparseMatDescr_t`, the `hipsparseIndexBase_t` can be set using
/// `hipsparseSetMatIndexBase()`. The current `hipsparseIndexBase_t` of a matrix
/// can be obtained by `hipsparseGetMatIndexBase()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseIndexBase_t(pub ::core::ffi::c_int);
impl hipsparseOperation_t {
    /// Operate with matrix
    pub const HIPSPARSE_OPERATION_NON_TRANSPOSE: hipsparseOperation_t = hipsparseOperation_t(0);
    /// Operate with transpose
    pub const HIPSPARSE_OPERATION_TRANSPOSE: hipsparseOperation_t = hipsparseOperation_t(1);
    /// Operate with conjugate transpose
    pub const HIPSPARSE_OPERATION_CONJUGATE_TRANSPOSE: hipsparseOperation_t =
        hipsparseOperation_t(2);
}
#[repr(transparent)]
/// Specify whether the matrix is to be transposed or not.
///
/// # Details
///
/// The `hipsparseOperation_t` indicates the operation performed with the given matrix.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseOperation_t(pub ::core::ffi::c_int);
impl hipsparseHybPartition_t {
    /// Automatically decide on ELL nnz per row
    pub const HIPSPARSE_HYB_PARTITION_AUTO: hipsparseHybPartition_t = hipsparseHybPartition_t(0);
    /// User specifies ELL nnz per row
    pub const HIPSPARSE_HYB_PARTITION_USER: hipsparseHybPartition_t = hipsparseHybPartition_t(1);
    /// Max ELL nnz per row, no COO part
    pub const HIPSPARSE_HYB_PARTITION_MAX: hipsparseHybPartition_t = hipsparseHybPartition_t(2);
}
#[repr(transparent)]
/// HYB matrix partitioning type.
///
/// # Details
///
/// The `hipsparseHybPartition_t` type indicates how the hybrid format partitioning
/// between COO and ELL storage formats is performed.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseHybPartition_t(pub ::core::ffi::c_int);
impl hipsparseSolvePolicy_t {
    /// No level information generated
    pub const HIPSPARSE_SOLVE_POLICY_NO_LEVEL: hipsparseSolvePolicy_t = hipsparseSolvePolicy_t(0);
    /// Generate level information
    pub const HIPSPARSE_SOLVE_POLICY_USE_LEVEL: hipsparseSolvePolicy_t = hipsparseSolvePolicy_t(1);
}
#[repr(transparent)]
/// Specify policy in triangular solvers and factorizations.
///
/// # Details
///
/// The `hipsparseSolvePolicy_t` type indicates the solve policy for the triangular
/// solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSolvePolicy_t(pub ::core::ffi::c_int);
impl hipsparseSideMode_t {
    pub const HIPSPARSE_SIDE_LEFT: hipsparseSideMode_t = hipsparseSideMode_t(0);
    pub const HIPSPARSE_SIDE_RIGHT: hipsparseSideMode_t = hipsparseSideMode_t(1);
}
#[repr(transparent)]
/// \\cond DO_NOT_DOCUMENT
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSideMode_t(pub ::core::ffi::c_int);
impl hipsparseDirection_t {
    /// Parse the matrix by rows
    pub const HIPSPARSE_DIRECTION_ROW: hipsparseDirection_t = hipsparseDirection_t(0);
    /// Parse the matrix by columns
    pub const HIPSPARSE_DIRECTION_COLUMN: hipsparseDirection_t = hipsparseDirection_t(1);
}
#[repr(transparent)]
/// Specify the matrix direction.
///
/// # Details
///
/// The `hipsparseDirection_t` indicates whether a dense matrix should be parsed by
/// rows or by columns, assuming column-major storage.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseDirection_t(pub ::core::ffi::c_int);
impl hipsparseCsr2CscAlg_t {
    pub const HIPSPARSE_CSR2CSC_ALG_DEFAULT: hipsparseCsr2CscAlg_t = hipsparseCsr2CscAlg_t(0);
    pub const HIPSPARSE_CSR2CSC_ALG1: hipsparseCsr2CscAlg_t = hipsparseCsr2CscAlg_t(1);
    pub const HIPSPARSE_CSR2CSC_ALG2: hipsparseCsr2CscAlg_t = hipsparseCsr2CscAlg_t(2);
}
#[repr(transparent)]
/// List of hipsparse csr2csc algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseCsr2CscAlg_t` algorithms that can be used by the hipSPARSE
/// library routines `hipsparseCsr2cscEx2_bufferSize` and `hipsparseCsr2cscEx2`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseCsr2CscAlg_t(pub ::core::ffi::c_int);
/// Generic API opaque structure holding information for a sparse vector.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information for a sparse vector. It must
/// be initialized using `hipsparseCreateSpVec()`, and the returned descriptor
/// is used in the hipSPARSE generic APIs involving sparse vectors. It should be destroyed at the end using
/// `hipsparseDestroySpVec()`.
pub type hipsparseSpVecDescr_t = *mut ::core::ffi::c_void;
/// Generic API opaque structure holding information for a dense vector.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information for a dense vector. It must
/// be initialized using `hipsparseCreateDnVec()`, and the returned descriptor
/// is used in the hipSPARSE generic APIs involving dense vectors. It should be destroyed at the end using
/// `hipsparseDestroyDnVec()`.
pub type hipsparseDnVecDescr_t = *mut ::core::ffi::c_void;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipsparseSpMatDescr_st {
    _unused: [u8; 0],
}
/// Generic API opaque structure holding information for a sparse matrix.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information for a sparse matrix. It must
/// be initialized using either `hipsparseCreateCoo()` (for COO format), `hipsparseCreateCooAoS()` (for COO AOS format),
/// `hipsparseCreateCsr()` (for CSR format), `hipsparseCreateCsc()` (for CSC format), `hipsparseCreateBlockedEll()`
/// (for Blocked ELL format), `hipsparseCreateSlicedEll()` (for Sliced ELL format), or `hipsparseCreateBsr()`
/// (for BSR format). The returned descriptor is used in the hipSPARSE generic APIs involving sparse matrices.
/// It should be destroyed at the end using `hipsparseDestroySpMat()`.
pub type hipsparseSpMatDescr_t = *mut hipsparseSpMatDescr_st;
/// Generic API opaque structure holding information for a dense matrix.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information for a dense matrix. It must
/// be initialized using `hipsparseCreateDnMat()`, and the returned descriptor
/// is used in the hipSPARSE generic APIs involving dense matrices. It should be destroyed at the end using
/// `hipsparseDestroyDnMat()`.
pub type hipsparseDnMatDescr_t = *mut ::core::ffi::c_void;
/// Generic API opaque structure holding information for a sparse vector.
///
/// # Details
///
/// The hipSPARSE (const) descriptor is an opaque structure holding information for a sparse vector. It must
/// be initialized using `hipsparseCreateConstSpVec()`, and the returned descriptor
/// is used in the hipSPARSE generic APIs involving sparse vectors. It should be destroyed at the end using
/// `hipsparseDestroySpVec()`.
pub type hipsparseConstSpVecDescr_t = *const ::core::ffi::c_void;
/// Generic API opaque structure holding information for a dense vector.
///
/// # Details
///
/// The hipSPARSE (const) descriptor is an opaque structure holding information for a dense vector. It must
/// be initialized using `hipsparseCreateConstDnVec()`, and the returned descriptor
/// is used in the hipSPARSE generic APIs involving dense vectors. It should be destroyed at the end using
/// `hipsparseDestroyDnVec()`.
pub type hipsparseConstDnVecDescr_t = *const ::core::ffi::c_void;
/// Generic API opaque structure holding information for a sparse matrix.
///
/// # Details
///
/// The hipSPARSE (const) descriptor is an opaque structure holding information for a sparse matrix. It must
/// be initialized using `hipsparseCreateConstSpMat()`, and the returned descriptor
/// is used in the hipSPARSE generic APIs involving sparse matrices. It should be destroyed at the end using
/// `hipsparseDestroySpMat()`.
pub type hipsparseConstSpMatDescr_t = *const hipsparseSpMatDescr_st;
/// Generic API opaque structure holding information for a dense matrix.
///
/// # Details
///
/// The hipSPARSE (const) descriptor is an opaque structure holding information for a dense matrix. It must
/// be initialized using `hipsparseCreateConstDnMat()`, and the returned descriptor
/// is used in the hipSPARSE generic APIs involving dense matrices. It should be destroyed at the end using
/// `hipsparseDestroyDnMat()`.
pub type hipsparseConstDnMatDescr_t = *const ::core::ffi::c_void;
/// \\cond DO_NOT_DOCUMENT
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipsparseSpGEMMDescr {
    _unused: [u8; 0],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipsparseSpSVDescr {
    _unused: [u8; 0],
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipsparseSpSMDescr {
    _unused: [u8; 0],
}
/// Generic API opaque structure holding information for a SpGEMM calculation.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information that is used in `hipsparseSpGEMM_workEstimation()`,
/// `hipsparseSpGEMMreuse_workEstimation()`, `hipsparseSpGEMMreuse_nnz()`, `hipsparseSpGEMM_compute()`,
/// `hipsparseSpGEMMreuse_compute()`, `hipsparseSpGEMM_copy()`, and `hipsparseSpGEMMreuse_copy()`. It must
/// be initialized using `hipsparseSpGEMM_createDescr()`. It should be destroyed at the end using
/// `hipsparseSpGEMM_destroyDescr()`.
pub type hipsparseSpGEMMDescr_t = *mut hipsparseSpGEMMDescr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hipsparseSpGEAMDescr {
    _unused: [u8; 0],
}
/// Generic API opaque structure holding information for a SpGEAM calculation.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information that is used in `hipsparseSpGEAM_bufferSize()`,
/// `hipsparseSpGEAM_nnz()`, and `hipsparseSpGEAM()`. It must be initialized using `hipsparseSpGEAM_createDescr()`. It
/// should be destroyed at the end using `hipsparseSpGEAM_destroyDescr()`.
pub type hipsparseSpGEAMDescr_t = *mut hipsparseSpGEAMDescr;
/// Generic API opaque structure holding information for a SpSV calculation.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information that is used in `hipsparseSpSV_bufferSize()`,
/// `hipsparseSpSV_analysis()`, and `hipsparseSpSV_solve()`. It must be initialized using `hipsparseSpSV_createDescr()`.
/// It should be destroyed at the end using `hipsparseSpSV_destroyDescr()`.
pub type hipsparseSpSVDescr_t = *mut hipsparseSpSVDescr;
/// Generic API opaque structure holding information for a SpSM calculation.
///
/// # Details
///
/// The hipSPARSE descriptor is an opaque structure holding information that is used in `hipsparseSpSM_bufferSize()`,
/// `hipsparseSpSM_analysis()`, and `hipsparseSpSM_solve()`. It must be initialized using `hipsparseSpSM_createDescr()`.
/// It should be destroyed at the end using `hipsparseSpSM_destroyDescr()`.
pub type hipsparseSpSMDescr_t = *mut hipsparseSpSMDescr;
impl hipsparseFormat_t {
    /// Compressed sparse row
    pub const HIPSPARSE_FORMAT_CSR: hipsparseFormat_t = hipsparseFormat_t(1);
    /// Compressed sparse column
    pub const HIPSPARSE_FORMAT_CSC: hipsparseFormat_t = hipsparseFormat_t(2);
    /// Coordinate - structure of arrays
    pub const HIPSPARSE_FORMAT_COO: hipsparseFormat_t = hipsparseFormat_t(3);
    /// Coordinate - array of structures
    pub const HIPSPARSE_FORMAT_COO_AOS: hipsparseFormat_t = hipsparseFormat_t(4);
    /// Blocked ELL
    pub const HIPSPARSE_FORMAT_BLOCKED_ELL: hipsparseFormat_t = hipsparseFormat_t(5);
    /// Sliced ELL
    pub const HIPSPARSE_FORMAT_SLICED_ELL: hipsparseFormat_t = hipsparseFormat_t(6);
    /// Block sparse row
    pub const HIPSPARSE_FORMAT_BSR: hipsparseFormat_t = hipsparseFormat_t(7);
}
#[repr(transparent)]
/// List of hipSPARSE sparse matrix formats.
///
/// # Details
///
/// This is a list of the `hipsparseFormat_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseFormat_t(pub ::core::ffi::c_int);
impl hipsparseOrder_t {
    pub const HIPSPARSE_ORDER_COLUMN: hipsparseOrder_t = hipsparseOrder_t(1);
    /// Column major
    pub const HIPSPARSE_ORDER_COL: hipsparseOrder_t = hipsparseOrder_t(1);
    /// Row major
    pub const HIPSPARSE_ORDER_ROW: hipsparseOrder_t = hipsparseOrder_t(2);
}
#[repr(transparent)]
/// List of hipSPARSE dense matrix memory layout ordering.
///
/// # Details
///
/// This is a list of the `hipsparseOrder_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseOrder_t(pub ::core::ffi::c_int);
impl hipsparseIndexType_t {
    /// 16-bit unsigned integer indices
    pub const HIPSPARSE_INDEX_16U: hipsparseIndexType_t = hipsparseIndexType_t(1);
    /// 32-bit signed integer indices
    pub const HIPSPARSE_INDEX_32I: hipsparseIndexType_t = hipsparseIndexType_t(2);
    /// 64-bit signed integer indices
    pub const HIPSPARSE_INDEX_64I: hipsparseIndexType_t = hipsparseIndexType_t(3);
}
#[repr(transparent)]
/// List of hipSPARSE index type used by sparse matrix indices.
///
/// # Details
///
/// This is a list of the `hipsparseIndexType_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseIndexType_t(pub ::core::ffi::c_int);
impl hipsparseSpMVAlg_t {
    pub const HIPSPARSE_MV_ALG_DEFAULT: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(0);
    pub const HIPSPARSE_COOMV_ALG: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(1);
    pub const HIPSPARSE_CSRMV_ALG1: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(2);
    pub const HIPSPARSE_CSRMV_ALG2: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(3);
    pub const HIPSPARSE_SPMV_ALG_DEFAULT: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(0);
    pub const HIPSPARSE_SPMV_COO_ALG1: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(1);
    pub const HIPSPARSE_SPMV_CSR_ALG1: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(2);
    pub const HIPSPARSE_SPMV_CSR_ALG2: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(3);
    pub const HIPSPARSE_SPMV_COO_ALG2: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(4);
    pub const HIPSPARSE_SPMV_SELL_ALG1: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(5);
    pub const HIPSPARSE_SPMV_BSR_ALG1: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(6);
    pub const HIPSPARSE_SPMV_CSR_ALG3: hipsparseSpMVAlg_t = hipsparseSpMVAlg_t(7);
}
#[repr(transparent)]
/// List of hipSPARSE SpMV algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSpMVAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSpMVAlg_t(pub ::core::ffi::c_int);
impl hipsparseSpMMAlg_t {
    /// Default algorithm
    pub const HIPSPARSE_MM_ALG_DEFAULT: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(0);
    /// COO algorithm 1
    pub const HIPSPARSE_COOMM_ALG1: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(1);
    /// COO algorithm 2
    pub const HIPSPARSE_COOMM_ALG2: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(2);
    /// COO algorithm 3
    pub const HIPSPARSE_COOMM_ALG3: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(3);
    /// CSR algorithm 1
    pub const HIPSPARSE_CSRMM_ALG1: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(4);
    /// Default algorithm
    pub const HIPSPARSE_SPMM_ALG_DEFAULT: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(0);
    /// COO algorithm 1
    pub const HIPSPARSE_SPMM_COO_ALG1: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(1);
    /// COO algorithm 2
    pub const HIPSPARSE_SPMM_COO_ALG2: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(2);
    /// COO algorithm 3
    pub const HIPSPARSE_SPMM_COO_ALG3: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(3);
    /// COO algorithm 4
    pub const HIPSPARSE_SPMM_COO_ALG4: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(5);
    /// CSR algorithm 1
    pub const HIPSPARSE_SPMM_CSR_ALG1: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(4);
    /// CSR algorithm 2
    pub const HIPSPARSE_SPMM_CSR_ALG2: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(6);
    /// CSR algorithm 3
    pub const HIPSPARSE_SPMM_CSR_ALG3: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(12);
    /// Blocked ELL algorithm 1
    pub const HIPSPARSE_SPMM_BLOCKED_ELL_ALG1: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(13);
    /// BSR algorithm 1
    pub const HIPSPARSE_SPMM_BSR_ALG1: hipsparseSpMMAlg_t = hipsparseSpMMAlg_t(14);
}
#[repr(transparent)]
/// List of hipSPARSE SpMM algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSpMMAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSpMMAlg_t(pub ::core::ffi::c_int);
impl hipsparseSparseToDenseAlg_t {
    pub const HIPSPARSE_SPARSETODENSE_ALG_DEFAULT: hipsparseSparseToDenseAlg_t =
        hipsparseSparseToDenseAlg_t(0);
}
#[repr(transparent)]
/// List of hipSPARSE SparseToDense algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSparseToDenseAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSparseToDenseAlg_t(pub ::core::ffi::c_int);
impl hipsparseDenseToSparseAlg_t {
    pub const HIPSPARSE_DENSETOSPARSE_ALG_DEFAULT: hipsparseDenseToSparseAlg_t =
        hipsparseDenseToSparseAlg_t(0);
}
#[repr(transparent)]
/// List of hipSPARSE DenseToSparse algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseDenseToSparseAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseDenseToSparseAlg_t(pub ::core::ffi::c_int);
impl hipsparseSDDMMAlg_t {
    pub const HIPSPARSE_SDDMM_ALG_DEFAULT: hipsparseSDDMMAlg_t = hipsparseSDDMMAlg_t(0);
}
#[repr(transparent)]
/// List of hipSPARSE SDDMM algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSDDMMAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSDDMMAlg_t(pub ::core::ffi::c_int);
impl hipsparseSpSVAlg_t {
    pub const HIPSPARSE_SPSV_ALG_DEFAULT: hipsparseSpSVAlg_t = hipsparseSpSVAlg_t(0);
}
#[repr(transparent)]
/// List of hipSPARSE SpSV algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSpSVAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSpSVAlg_t(pub ::core::ffi::c_int);
impl hipsparseSpSMAlg_t {
    pub const HIPSPARSE_SPSM_ALG_DEFAULT: hipsparseSpSMAlg_t = hipsparseSpSMAlg_t(0);
}
#[repr(transparent)]
/// List of hipSPARSE SpSM algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSpSMAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSpSMAlg_t(pub ::core::ffi::c_int);
impl hipsparseSpMatAttribute_t {
    /// Fill mode attribute
    pub const HIPSPARSE_SPMAT_FILL_MODE: hipsparseSpMatAttribute_t = hipsparseSpMatAttribute_t(0);
    /// Diag type attribute
    pub const HIPSPARSE_SPMAT_DIAG_TYPE: hipsparseSpMatAttribute_t = hipsparseSpMatAttribute_t(1);
}
#[repr(transparent)]
/// List of hipSPARSE attributes.
///
/// # Details
///
/// This is a list of the `hipsparseSpMatAttribute_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSpMatAttribute_t(pub ::core::ffi::c_int);
impl hipsparseSpGEMMAlg_t {
    pub const HIPSPARSE_SPGEMM_DEFAULT: hipsparseSpGEMMAlg_t = hipsparseSpGEMMAlg_t(0);
    pub const HIPSPARSE_SPGEMM_CSR_ALG_DETERMINISTIC: hipsparseSpGEMMAlg_t =
        hipsparseSpGEMMAlg_t(1);
    pub const HIPSPARSE_SPGEMM_CSR_ALG_NONDETERMINISTIC: hipsparseSpGEMMAlg_t =
        hipsparseSpGEMMAlg_t(2);
    pub const HIPSPARSE_SPGEMM_ALG1: hipsparseSpGEMMAlg_t = hipsparseSpGEMMAlg_t(3);
    pub const HIPSPARSE_SPGEMM_ALG2: hipsparseSpGEMMAlg_t = hipsparseSpGEMMAlg_t(4);
    pub const HIPSPARSE_SPGEMM_ALG3: hipsparseSpGEMMAlg_t = hipsparseSpGEMMAlg_t(5);
}
#[repr(transparent)]
/// List of hipSPARSE SpGEMM algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSpGEMMAlg_t` types that are used by the hipSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSpGEMMAlg_t(pub ::core::ffi::c_int);
impl hipsparseSpGEAMAlg_t {
    /// Default SpGEAM algorithm.
    pub const HIPSPARSE_SPGEAM_ALG1: hipsparseSpGEAMAlg_t = hipsparseSpGEAMAlg_t(0);
}
#[repr(transparent)]
/// List of hipSPARSE SpGEAM algorithms.
///
/// # Details
///
/// This is a list of the `hipsparseSpGEAMAlg_t` types that are used by the hipSPARSE
/// library to perform sparse matrix sparse matrix addition.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipsparseSpGEAMAlg_t(pub ::core::ffi::c_int);
