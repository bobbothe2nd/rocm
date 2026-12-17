/// Used to specify the logging layer mode using a bitwise combination\nof ``rocblas_layer_mode`` values.
pub type rocblas_layer_mode_flags = u32;
impl rocblas_layer_mode_ex_ {
    /// Enable logging for kernel calls.
    pub const rocblas_layer_mode_ex_log_kernel: rocblas_layer_mode_ex_ = rocblas_layer_mode_ex_(16);
}
#[repr(transparent)]
/// Used to expand the logging layer modes offered for rocSOLVER logging.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_layer_mode_ex_(pub ::core::ffi::c_int);
/// Used to expand the logging layer modes offered for rocSOLVER logging.
pub use self::rocblas_layer_mode_ex_ as rocblas_layer_mode_ex;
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
impl rocblas_svect_ {
    /// The entire associated orthogonal/unitary matrix is computed.
    pub const rocblas_svect_all: rocblas_svect_ = rocblas_svect_(191);
    /// Only the singular vectors are computed and\nstored in the output array.
    pub const rocblas_svect_singular: rocblas_svect_ = rocblas_svect_(192);
    /// Only the singular vectors are computed and\noverwrite the input matrix.
    pub const rocblas_svect_overwrite: rocblas_svect_ = rocblas_svect_(193);
    /// No singular vectors are computed.
    pub const rocblas_svect_none: rocblas_svect_ = rocblas_svect_(194);
}
#[repr(transparent)]
/// Used to specify how the singular vectors are computed and\nstored.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_svect_(pub ::core::ffi::c_int);
/// Used to specify how the singular vectors are computed and\nstored.
pub use self::rocblas_svect_ as rocblas_svect;
impl rocblas_workmode_ {
    /// Out-of-place computations are allowed. This\nrequires extra device memory for the workspace.
    pub const rocblas_outofplace: rocblas_workmode_ = rocblas_workmode_(201);
    /// If not enough memory is available, this forces in-place computations.
    pub const rocblas_inplace: rocblas_workmode_ = rocblas_workmode_(202);
}
#[repr(transparent)]
/// Used to enable the use of fast algorithms (with out-of-place\ncomputations) in some of the routines.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_workmode_(pub ::core::ffi::c_int);
/// Used to enable the use of fast algorithms (with out-of-place\ncomputations) in some of the routines.
pub use self::rocblas_workmode_ as rocblas_workmode;
impl rocblas_evect_ {
    /// Compute eigenvectors for the original symmetric/Hermitian\nmatrix.
    pub const rocblas_evect_original: rocblas_evect_ = rocblas_evect_(211);
    /// Compute eigenvectors for the symmetric tridiagonal\nmatrix.
    pub const rocblas_evect_tridiagonal: rocblas_evect_ = rocblas_evect_(212);
    /// No eigenvectors are computed.
    pub const rocblas_evect_none: rocblas_evect_ = rocblas_evect_(213);
}
#[repr(transparent)]
/// Used to specify how the eigenvectors are to be computed
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_evect_(pub ::core::ffi::c_int);
/// Used to specify how the eigenvectors are to be computed
pub use self::rocblas_evect_ as rocblas_evect;
impl rocblas_eform_ {
    /// The problem is \\f$Ax = \\lambda Bx\\f$.
    pub const rocblas_eform_ax: rocblas_eform_ = rocblas_eform_(221);
    /// The problem is \\f$ABx = \\lambda x\\f$.
    pub const rocblas_eform_abx: rocblas_eform_ = rocblas_eform_(222);
    /// The problem is \\f$BAx = \\lambda x\\f$.
    pub const rocblas_eform_bax: rocblas_eform_ = rocblas_eform_(223);
}
#[repr(transparent)]
/// Used to specify the form of the generalized eigenproblem.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_eform_(pub ::core::ffi::c_int);
/// Used to specify the form of the generalized eigenproblem.
pub use self::rocblas_eform_ as rocblas_eform;
impl rocblas_erange_ {
    /// All eigenvalues will be found.
    pub const rocblas_erange_all: rocblas_erange_ = rocblas_erange_(231);
    /// All eigenvalues in the half-open interval\n\\f$(vl, vu]\\f$ will be found.
    pub const rocblas_erange_value: rocblas_erange_ = rocblas_erange_(232);
    /// The \\f$il\\f$-th through \\f$iu\\f$-th eigenvalues will be found.
    pub const rocblas_erange_index: rocblas_erange_ = rocblas_erange_(233);
}
#[repr(transparent)]
/// Used to specify the type of range in which eigenvalues will be found\nin partial eigenvalue decompositions.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_erange_(pub ::core::ffi::c_int);
/// Used to specify the type of range in which eigenvalues will be found\nin partial eigenvalue decompositions.
pub use self::rocblas_erange_ as rocblas_erange;
impl rocblas_eorder_ {
    /// The computed eigenvalues will be grouped by split-off\nblocks and arranged in increasing order within each block.
    pub const rocblas_eorder_blocks: rocblas_eorder_ = rocblas_eorder_(241);
    /// All computed eigenvalues of the entire matrix will be\nordered from smallest to largest.
    pub const rocblas_eorder_entire: rocblas_eorder_ = rocblas_eorder_(242);
}
#[repr(transparent)]
/// Used to specify whether the eigenvalues are grouped and ordered by blocks.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_eorder_(pub ::core::ffi::c_int);
/// Used to specify whether the eigenvalues are grouped and ordered by blocks.
pub use self::rocblas_eorder_ as rocblas_eorder;
impl rocblas_esort_ {
    /// The computed eigenvalues will not be sorted.
    pub const rocblas_esort_none: rocblas_esort_ = rocblas_esort_(251);
    /// The computed eigenvalues will be sorted in ascending order.
    pub const rocblas_esort_ascending: rocblas_esort_ = rocblas_esort_(252);
}
#[repr(transparent)]
/// Used in the Jacobi methods to specify whether the eigenvalues are sorted\nin increasing order.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_esort_(pub ::core::ffi::c_int);
/// Used in the Jacobi methods to specify whether the eigenvalues are sorted\nin increasing order.
pub use self::rocblas_esort_ as rocblas_esort;
impl rocblas_srange_ {
    /// All singular values will be found.
    pub const rocblas_srange_all: rocblas_srange_ = rocblas_srange_(261);
    /// All singular values in the half-open interval\n\\f$(vl, vu]\\f$ will be found.
    pub const rocblas_srange_value: rocblas_srange_ = rocblas_srange_(262);
    /// The \\f$il\\f$-th through \\f$iu\\f$-th singular values will be found.
    pub const rocblas_srange_index: rocblas_srange_ = rocblas_srange_(263);
}
#[repr(transparent)]
/// Used to specify the type of range in which singular values will be found\nin partial singular value decompositions
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_srange_(pub ::core::ffi::c_int);
/// Used to specify the type of range in which singular values will be found\nin partial singular value decompositions
pub use self::rocblas_srange_ as rocblas_srange;
impl rocblas_pivot_ {
    /// The i-th rotation is applied on plane (i,i+1).
    pub const rocblas_pivot_variable: rocblas_pivot_ = rocblas_pivot_(281);
    /// The i-th rotation is applied on plane (1,i+1).
    pub const rocblas_pivot_top: rocblas_pivot_ = rocblas_pivot_(282);
    /// The i-th rotation is applied on plane (i,m) or (i,n).
    pub const rocblas_pivot_bottom: rocblas_pivot_ = rocblas_pivot_(283);
}
#[repr(transparent)]
/// Used to specify the planes on which a sequence of Givens rotations is applied.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocblas_pivot_(pub ::core::ffi::c_int);
/// Used to specify the planes on which a sequence of Givens rotations is applied.
pub use self::rocblas_pivot_ as rocblas_pivot;
