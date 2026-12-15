/// Struct to represent a complex number with float precision real and imaginary parts.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct rocsparse_float_complex {
    /// real part.
    pub x: f32,
    /// imaginary part.
    pub y: f32,
}
/// Struct to represent a complex number with double precision real and imaginary parts.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct rocsparse_double_complex {
    /// real part.
    pub x: f64,
    /// imaginary part.
    pub y: f64,
}
/// Struct to represent a 16-bit brain floating-point number.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct rocsparse_bfloat16 {
    /// brain float storage.
    pub data: u16,
}
pub type rocsparse_int = i32;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_handle {
    _unused: [u8; 0],
}
/// types_module
/// Handle to the rocSPARSE library context queue.
///
/// # Details
///
/// The rocSPARSE handle is a structure holding the rocSPARSE library context. It must
/// be initialized using `rocsparse_create_handle()`, and the returned handle must be
/// passed to all subsequent library function calls. It should be destroyed at the end
/// using `rocsparse_destroy_handle()`.
pub type rocsparse_handle = *mut _rocsparse_handle;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_error {
    _unused: [u8; 0],
}
/// types_module
/// Descriptor of the error.
///
/// # Details
///
/// The rocSPARSE error descriptor is a structure holding the information related to an error
/// that occurred during the execution of a rocSPARSE routine.
/// It should be destroyed using `rocsparse_destroy_error()`.
pub type rocsparse_error = *mut _rocsparse_error;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_mat_descr {
    _unused: [u8; 0],
}
/// types_module
/// Descriptor of the matrix.
///
/// # Details
///
/// The rocSPARSE matrix descriptor is a structure holding all properties of a matrix.
/// It must be initialized using `rocsparse_create_mat_descr()`, and the returned
/// descriptor must be passed to all subsequent library calls that involve the matrix.
/// It should be destroyed at the end using `rocsparse_destroy_mat_descr()`.
pub type rocsparse_mat_descr = *mut _rocsparse_mat_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_hyb_mat {
    _unused: [u8; 0],
}
/// types_module
/// HYB matrix storage format.
///
/// # Details
///
/// The rocSPARSE HYB matrix structure holds the HYB matrix. It must be initialized using
/// `rocsparse_create_hyb_mat()`, and the returned HYB matrix must be passed to all
/// subsequent library calls that involve the matrix. It should be destroyed at the end
/// using `rocsparse_destroy_hyb_mat()`.
pub type rocsparse_hyb_mat = *mut _rocsparse_hyb_mat;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_mat_info {
    _unused: [u8; 0],
}
/// types_module
/// Info structure to hold all matrix meta data.
///
/// # Details
///
/// The rocSPARSE matrix info is a structure holding all matrix information that is
/// gathered during analysis routines. It must be initialized using
/// `rocsparse_create_mat_info()`, and the returned info structure must be passed to all
/// subsequent library calls that require additional matrix information. It should be
/// destroyed at the end using `rocsparse_destroy_mat_info()`.
pub type rocsparse_mat_info = *mut _rocsparse_mat_info;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_spvec_descr {
    _unused: [u8; 0],
}
/// types_module
/// Generic API descriptor of the sparse vector.
///
/// # Details
///
/// The rocSPARSE sparse vector descriptor is a structure holding all properties of a sparse vector.
/// It must be initialized using `rocsparse_create_spvec_descr()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the sparse vector.
/// It should be destroyed at the end using `rocsparse_destroy_spvec_descr()`.
pub type rocsparse_spvec_descr = *mut _rocsparse_spvec_descr;
/// types_module
/// Generic API descriptor of the sparse vector.
///
/// # Details
///
/// The rocSPARSE constant sparse vector descriptor is a structure holding all properties of a sparse vector.
/// It must be initialized using [``rocsparse_create_const_spvec_descr`]()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the sparse vector.
/// It should be destroyed at the end using `rocsparse_destroy_spvec_descr()`.
pub type rocsparse_const_spvec_descr = *const _rocsparse_spvec_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_spmat_descr {
    _unused: [u8; 0],
}
/// types_module
/// Generic API descriptor of the sparse matrix.
///
/// # Details
///
/// The rocSPARSE sparse matrix descriptor is a structure holding all properties of a sparse matrix.
/// It must be initialized using `rocsparse_create_coo_descr()`, `rocsparse_create_coo_aos_descr()`,
/// `rocsparse_create_bsr_descr()`, `rocsparse_create_csr_descr()`, `rocsparse_create_csc_descr()`,
/// `rocsparse_create_ell_descr()`, or `rocsparse_create_bell_descr()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the sparse matrix.
/// It should be destroyed at the end using `rocsparse_destroy_spmat_descr()`.
pub type rocsparse_spmat_descr = *mut _rocsparse_spmat_descr;
/// types_module
/// Generic API descriptor of the sparse matrix.
///
/// # Details
///
/// The rocSPARSE constant sparse matrix descriptor is a structure holding all properties of a sparse matrix.
/// It must be initialized using `rocsparse_create_const_coo_descr()`,
/// `rocsparse_create_const_csr_descr()`, `rocsparse_create_const_csc_descr()`,
/// `rocsparse_create_const_bsr_descr()`, or `rocsparse_create_const_bell_descr()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the sparse matrix.
/// It should be destroyed at the end using `rocsparse_destroy_spmat_descr()`.
pub type rocsparse_const_spmat_descr = *const _rocsparse_spmat_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_dnvec_descr {
    _unused: [u8; 0],
}
/// types_module
/// Generic API descriptor of the dense vector.
///
/// # Details
///
/// The rocSPARSE dense vector descriptor is a structure holding all properties of a dense vector.
/// It must be initialized using `rocsparse_create_dnvec_descr()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the dense vector.
/// It should be destroyed at the end using `rocsparse_destroy_dnvec_descr()`.
pub type rocsparse_dnvec_descr = *mut _rocsparse_dnvec_descr;
/// types_module
/// Generic API descriptor of the dense vector.
///
/// # Details
///
/// The rocSPARSE constant dense vector descriptor is a structure holding all properties of a dense vector.
/// It must be initialized using `rocsparse_create_const_dnvec_descr()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the dense vector.
/// It should be destroyed at the end using `rocsparse_destroy_dnvec_descr()`.
pub type rocsparse_const_dnvec_descr = *const _rocsparse_dnvec_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_dnmat_descr {
    _unused: [u8; 0],
}
/// types_module
/// Generic API descriptor of the dense matrix.
///
/// # Details
///
/// The rocSPARSE dense matrix descriptor is a structure holding all properties of a dense matrix.
/// It must be initialized using `rocsparse_create_dnmat_descr()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the dense matrix.
/// It should be destroyed at the end using `rocsparse_destroy_dnmat_descr()`.
pub type rocsparse_dnmat_descr = *mut _rocsparse_dnmat_descr;
/// types_module
/// Generic API descriptor of the dense matrix.
///
/// # Details
///
/// The rocSPARSE constant dense matrix descriptor is a structure holding all properties of a dense matrix.
/// It must be initialized using `rocsparse_create_const_dnmat_descr()`, and the returned
/// descriptor must be passed to all subsequent generic API library calls that involve the dense matrix.
/// It should be destroyed at the end using `rocsparse_destroy_dnmat_descr()`.
pub type rocsparse_const_dnmat_descr = *const _rocsparse_dnmat_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_color_info {
    _unused: [u8; 0],
}
/// types_module
/// Coloring info structure to hold data gathered during analysis and later used in
/// rocSPARSE sparse matrix coloring routines.
///
/// # Details
///
/// The rocSPARSE color info is a structure holding coloring data that is
/// gathered during analysis routines. It must be initialized using
/// `rocsparse_create_color_info()`, and the returned info structure must be passed to all
/// subsequent library calls that require coloring information. It should be
/// destroyed at the end using `rocsparse_destroy_color_info()`.
pub type rocsparse_color_info = *mut _rocsparse_color_info;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_sparse_to_sparse_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_sparse_to_sparse_descr is a structure holding the rocSPARSE sparse_to_sparse
///descriptor data. It must be initialized using
///the `rocsparse_create_sparse_to_sparse_descr()` routine. It should be destroyed at the
///end using `rocsparse_destroy_sparse_to_sparse_descr()`.
pub type rocsparse_sparse_to_sparse_descr = *mut _rocsparse_sparse_to_sparse_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_extract_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_extract_descr is a structure holding the rocSPARSE extract
///descriptor data. It must be initialized using
///the `rocsparse_create_extract_descr()` routine. It should be destroyed at the
///end using `rocsparse_destroy_extract_descr()`.
pub type rocsparse_extract_descr = *mut _rocsparse_extract_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_spgeam_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_spgeam_descr is a structure holding the rocSPARSE spgeam
///descriptor data. It must be initialized using
///the `rocsparse_create_spgeam_descr()` routine. It should be destroyed at the
///end using `rocsparse_destroy_spgeam_descr()`.
pub type rocsparse_spgeam_descr = *mut _rocsparse_spgeam_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_spmv_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_spmv_descr is a structure holding the rocSPARSE spmv
///descriptor data. It must be initialized using
///the `rocsparse_create_spmv_descr()` routine. It should be destroyed at the
///end using `rocsparse_destroy_spmv_descr()`.
pub type rocsparse_spmv_descr = *mut _rocsparse_spmv_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_sptrsv_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_sptrsv_descr is a structure holding the rocSPARSE sptrsv
///descriptor data. It must be initialized using
///the `rocsparse_create_sptrsv_descr()` or `rocsparse_sptrsv_descr_create()` routine. It should be destroyed at the
///end using `rocsparse_destroy_sptrsv_descr()` or `rocsparse_sptrsv_descr_destroy()`.
pub type rocsparse_sptrsv_descr = *mut _rocsparse_sptrsv_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_sptrsm_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_sptrsm_descr is a structure holding the rocSPARSE sptrsm
///descriptor data. It must be initialized using
///the `rocsparse_create_sptrsm_descr()` routine. It should be destroyed at the
///end using `rocsparse_destroy_sptrsm_descr()`.
pub type rocsparse_sptrsm_descr = *mut _rocsparse_sptrsm_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_spic0_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_spic0_descr is a structure holding the rocSPARSE spic0
///descriptor data. It must be initialized using
///the `rocsparse_spic0_descr_create()` routine. It should be destroyed at the
///end using `rocsparse_spic0_descr_destroy()`.
pub type rocsparse_spic0_descr = *mut _rocsparse_spic0_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_spilu0_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_spilu0_descr is a structure holding the rocSPARSE spilu0
///descriptor data. It must be initialized using
///the `rocsparse_spilu0_descr_create()` routine. It should be destroyed at the
///end using `rocsparse_spilu0_descr_destroy()`.
pub type rocsparse_spilu0_descr = *mut _rocsparse_spilu0_descr;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct _rocsparse_spildlt0_descr {
    _unused: [u8; 0],
}
/// types_module
///\\p rocsparse_spildlt0_descr is a structure holding the rocSPARSE spildlt0
///descriptor data. It must be initialized using
///the `rocsparse_spildlt0_descr_create()` routine. It should be destroyed at the
///end using `rocsparse_spildlt0_descr_destroy()`.
pub type rocsparse_spildlt0_descr = *mut _rocsparse_spildlt0_descr;
impl rocsparse_operation_ {
    /// Operate with matrix.
    pub const rocsparse_operation_none: rocsparse_operation_ = rocsparse_operation_(111);
    /// Operate with transpose.
    pub const rocsparse_operation_transpose: rocsparse_operation_ = rocsparse_operation_(112);
    /// Operate with conj. transpose.
    pub const rocsparse_operation_conjugate_transpose: rocsparse_operation_ =
        rocsparse_operation_(113);
}
#[repr(transparent)]
/// types_module
/// Specify whether the matrix is to be transposed or not.
///
/// # Details
///
/// The [`rocsparse_operation`] indicates the operation performed with the given matrix.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_operation_(pub ::core::ffi::c_int);
/// types_module
/// Specify whether the matrix is to be transposed or not.
///
/// # Details
///
/// The [`rocsparse_operation`] indicates the operation performed with the given matrix.
pub use self::rocsparse_operation_ as rocsparse_operation;
impl rocsparse_index_base_ {
    /// Zero-based indexing.
    pub const rocsparse_index_base_zero: rocsparse_index_base_ = rocsparse_index_base_(0);
    /// One-based indexing.
    pub const rocsparse_index_base_one: rocsparse_index_base_ = rocsparse_index_base_(1);
}
#[repr(transparent)]
/// types_module
/// Specify the matrix index base.
///
/// # Details
///
/// The [`rocsparse_index_base`] indicates the index base of the indices. For a
/// given [`rocsparse_mat_descr`], the [`rocsparse_index_base`] can be set using
/// `rocsparse_set_mat_index_base()`. The current [`rocsparse_index_base`] of a matrix
/// can be obtained by `rocsparse_get_mat_index_base()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_index_base_(pub ::core::ffi::c_int);
/// types_module
/// Specify the matrix index base.
///
/// # Details
///
/// The [`rocsparse_index_base`] indicates the index base of the indices. For a
/// given [`rocsparse_mat_descr`], the [`rocsparse_index_base`] can be set using
/// `rocsparse_set_mat_index_base()`. The current [`rocsparse_index_base`] of a matrix
/// can be obtained by `rocsparse_get_mat_index_base()`.
pub use self::rocsparse_index_base_ as rocsparse_index_base;
impl rocsparse_matrix_type_ {
    /// General matrix type.
    pub const rocsparse_matrix_type_general: rocsparse_matrix_type_ = rocsparse_matrix_type_(0);
    /// Symmetric matrix type.
    pub const rocsparse_matrix_type_symmetric: rocsparse_matrix_type_ = rocsparse_matrix_type_(1);
    /// Hermitian matrix type.
    pub const rocsparse_matrix_type_hermitian: rocsparse_matrix_type_ = rocsparse_matrix_type_(2);
    /// Triangular matrix type.
    pub const rocsparse_matrix_type_triangular: rocsparse_matrix_type_ = rocsparse_matrix_type_(3);
}
#[repr(transparent)]
/// types_module
/// Specify the matrix type.
///
/// # Details
///
/// The [`rocsparse_matrix_type`] indicates the type of a matrix. For a given
/// [`rocsparse_mat_descr`], the [`rocsparse_matrix_type`] can be set using
/// `rocsparse_set_mat_type()`. The current [`rocsparse_matrix_type`] of a matrix can be
/// obtained by `rocsparse_get_mat_type()`.
/// For the matrix types [`rocsparse_matrix_type_symmetric`], [`rocsparse_matrix_type_hermitian`],
/// and [`rocsparse_matrix_type_triangular`], only the upper or lower part of the matrix
/// (specified by setting the [`rocsparse_fill_mode`]) is assumed to be stored. The purpose of this
/// is to minimize the amount of memory required to store the matrix.
/// Routines that accept [`rocsparse_matrix_type_symmetric`] or [`rocsparse_matrix_type_hermitian`]
/// will only read from the stored upper or lower part of the matrix but will perform the computation
/// as if the full symmetric/Hermitian matrix existed. For example, when computing \\f$y=A*x\\f$, where
/// A is symmetric and only the lower part is stored, internally the multiplication will be performed
/// in two steps. First, the computation \\f$y=(L+D)*x\\f$ will be performed. Secondly, the multiplication
/// will be completed by performing \\f$y=L^T*x + y\\f$. This second step involves a transposed
/// multiplication, which is slower. For this reason, where space allows, it is faster to store the
/// entire symmetric matrix and use [`rocsparse_matrix_type_general`] instead of
/// [`rocsparse_matrix_type_symmetric`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_matrix_type_(pub ::core::ffi::c_int);
/// types_module
/// Specify the matrix type.
///
/// # Details
///
/// The [`rocsparse_matrix_type`] indicates the type of a matrix. For a given
/// [`rocsparse_mat_descr`], the [`rocsparse_matrix_type`] can be set using
/// `rocsparse_set_mat_type()`. The current [`rocsparse_matrix_type`] of a matrix can be
/// obtained by `rocsparse_get_mat_type()`.
/// For the matrix types [`rocsparse_matrix_type_symmetric`], [`rocsparse_matrix_type_hermitian`],
/// and [`rocsparse_matrix_type_triangular`], only the upper or lower part of the matrix
/// (specified by setting the [`rocsparse_fill_mode`]) is assumed to be stored. The purpose of this
/// is to minimize the amount of memory required to store the matrix.
/// Routines that accept [`rocsparse_matrix_type_symmetric`] or [`rocsparse_matrix_type_hermitian`]
/// will only read from the stored upper or lower part of the matrix but will perform the computation
/// as if the full symmetric/Hermitian matrix existed. For example, when computing \\f$y=A*x\\f$, where
/// A is symmetric and only the lower part is stored, internally the multiplication will be performed
/// in two steps. First, the computation \\f$y=(L+D)*x\\f$ will be performed. Secondly, the multiplication
/// will be completed by performing \\f$y=L^T*x + y\\f$. This second step involves a transposed
/// multiplication, which is slower. For this reason, where space allows, it is faster to store the
/// entire symmetric matrix and use [`rocsparse_matrix_type_general`] instead of
/// [`rocsparse_matrix_type_symmetric`].
pub use self::rocsparse_matrix_type_ as rocsparse_matrix_type;
impl rocsparse_diag_type_ {
    /// Diagonal entries are non-unity.
    pub const rocsparse_diag_type_non_unit: rocsparse_diag_type_ = rocsparse_diag_type_(0);
    /// Diagonal entries are unity.
    pub const rocsparse_diag_type_unit: rocsparse_diag_type_ = rocsparse_diag_type_(1);
}
#[repr(transparent)]
/// types_module
/// Indicates if the diagonal entries are unity.
///
/// # Details
///
/// The [`rocsparse_diag_type`] indicates whether the diagonal entries of a matrix are
/// unity or not. If [`rocsparse_diag_type_unit`] is specified, all present diagonal
/// values will be ignored. For a given [`rocsparse_mat_descr`], the
/// [`rocsparse_diag_type`] can be set using `rocsparse_set_mat_diag_type()`. The current
/// [`rocsparse_diag_type`] of a matrix can be obtained by
/// `rocsparse_get_mat_diag_type()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_diag_type_(pub ::core::ffi::c_int);
/// types_module
/// Indicates if the diagonal entries are unity.
///
/// # Details
///
/// The [`rocsparse_diag_type`] indicates whether the diagonal entries of a matrix are
/// unity or not. If [`rocsparse_diag_type_unit`] is specified, all present diagonal
/// values will be ignored. For a given [`rocsparse_mat_descr`], the
/// [`rocsparse_diag_type`] can be set using `rocsparse_set_mat_diag_type()`. The current
/// [`rocsparse_diag_type`] of a matrix can be obtained by
/// `rocsparse_get_mat_diag_type()`.
pub use self::rocsparse_diag_type_ as rocsparse_diag_type;
impl rocsparse_fill_mode_ {
    /// Lower triangular part is stored.
    pub const rocsparse_fill_mode_lower: rocsparse_fill_mode_ = rocsparse_fill_mode_(0);
    /// Upper triangular part is stored.
    pub const rocsparse_fill_mode_upper: rocsparse_fill_mode_ = rocsparse_fill_mode_(1);
}
#[repr(transparent)]
/// types_module
/// Specify the matrix fill mode.
///
/// # Details
///
/// The [`rocsparse_fill_mode`] indicates whether the lower or the upper part is stored
/// in a sparse triangular matrix. For a given [`rocsparse_mat_descr`], the
/// [`rocsparse_fill_mode`] can be set using `rocsparse_set_mat_fill_mode()`. The current
/// [`rocsparse_fill_mode`] of a matrix can be obtained by
/// `rocsparse_get_mat_fill_mode()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_fill_mode_(pub ::core::ffi::c_int);
/// types_module
/// Specify the matrix fill mode.
///
/// # Details
///
/// The [`rocsparse_fill_mode`] indicates whether the lower or the upper part is stored
/// in a sparse triangular matrix. For a given [`rocsparse_mat_descr`], the
/// [`rocsparse_fill_mode`] can be set using `rocsparse_set_mat_fill_mode()`. The current
/// [`rocsparse_fill_mode`] of a matrix can be obtained by
/// `rocsparse_get_mat_fill_mode()`.
pub use self::rocsparse_fill_mode_ as rocsparse_fill_mode;
impl rocsparse_solve_mode_ {
    pub const rocsparse_solve_mode_triangular: rocsparse_solve_mode_ = rocsparse_solve_mode_(0);
    /// Diagonal solve \\f$D \\, y = \\alpha \\, x\\f$.
    pub const rocsparse_solve_mode_diagonal: rocsparse_solve_mode_ = rocsparse_solve_mode_(1);
}
#[repr(transparent)]
/// types_module
/// Select whether a solve stage performs a triangular or diagonal-only solve.
///
/// # Details
///
/// The [`rocsparse_solve_mode`] selects, for [`rocsparse_sptrsv`] and
/// [`rocsparse_sptrsm`], whether the compute stage performs the regular triangular
/// solve or a diagonal-only solve that reuses the diagonal positions collected during
/// the analysis stage. The diagonal-only mode is intended for the diagonal step of a
/// factored solve such as \\f$L D L^H\\f$; how the diagonal values are treated is then
/// selected separately by [`rocsparse_diagonal_modifier`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_solve_mode_(pub ::core::ffi::c_int);
/// types_module
/// Select whether a solve stage performs a triangular or diagonal-only solve.
///
/// # Details
///
/// The [`rocsparse_solve_mode`] selects, for [`rocsparse_sptrsv`] and
/// [`rocsparse_sptrsm`], whether the compute stage performs the regular triangular
/// solve or a diagonal-only solve that reuses the diagonal positions collected during
/// the analysis stage. The diagonal-only mode is intended for the diagonal step of a
/// factored solve such as \\f$L D L^H\\f$; how the diagonal values are treated is then
/// selected separately by [`rocsparse_diagonal_modifier`].
pub use self::rocsparse_solve_mode_ as rocsparse_solve_mode;
impl rocsparse_diagonal_modifier_ {
    /// Use \\f$d\\f$ (default).
    pub const rocsparse_diagonal_modifier_none: rocsparse_diagonal_modifier_ =
        rocsparse_diagonal_modifier_(0);
    /// Use \\f$|d|\\f$.
    pub const rocsparse_diagonal_modifier_absolute: rocsparse_diagonal_modifier_ =
        rocsparse_diagonal_modifier_(1);
}
#[repr(transparent)]
/// types_module
/// Select the function applied to each diagonal value in a diagonal solve.
///
/// # Details
///
/// When [`rocsparse_solve_mode`] is [`rocsparse_solve_mode_diagonal`], the
/// [`rocsparse_diagonal_modifier`] selects the element-wise function \\f$f\\f$ applied to
/// each diagonal entry \\f$d\\f$ before the solve: [`rocsparse_diagonal_modifier_none`] uses
/// \\f$d\\f$, while [`rocsparse_diagonal_modifier_absolute`] uses \\f$|d|\\f$, which turns
/// \\f$L |D| L^H\\f$ into an HPD operator (a valid inner product for Hermitian Krylov methods
/// even when \\f$D\\f$ is indefinite). It has no effect for a triangular solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_diagonal_modifier_(pub ::core::ffi::c_int);
/// types_module
/// Select the function applied to each diagonal value in a diagonal solve.
///
/// # Details
///
/// When [`rocsparse_solve_mode`] is [`rocsparse_solve_mode_diagonal`], the
/// [`rocsparse_diagonal_modifier`] selects the element-wise function \\f$f\\f$ applied to
/// each diagonal entry \\f$d\\f$ before the solve: [`rocsparse_diagonal_modifier_none`] uses
/// \\f$d\\f$, while [`rocsparse_diagonal_modifier_absolute`] uses \\f$|d|\\f$, which turns
/// \\f$L |D| L^H\\f$ into an HPD operator (a valid inner product for Hermitian Krylov methods
/// even when \\f$D\\f$ is indefinite). It has no effect for a triangular solve.
pub use self::rocsparse_diagonal_modifier_ as rocsparse_diagonal_modifier;
impl rocsparse_storage_mode_ {
    /// Matrix is sorted.
    pub const rocsparse_storage_mode_sorted: rocsparse_storage_mode_ = rocsparse_storage_mode_(0);
    /// Matrix is unsorted.
    pub const rocsparse_storage_mode_unsorted: rocsparse_storage_mode_ = rocsparse_storage_mode_(1);
}
#[repr(transparent)]
/// types_module
/// Specify whether the matrix is stored sorted or not.
///
/// # Details
///
/// The [`rocsparse_storage_mode`] indicates whether the matrix is stored as sorted or not.
/// For a given [`rocsparse_mat_descr`], the [`rocsparse_storage_mode`] can be set
/// using `rocsparse_set_mat_storage_mode()`. The current [`rocsparse_storage_mode`] of a
/// matrix can be obtained by `rocsparse_get_mat_storage_mode()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_storage_mode_(pub ::core::ffi::c_int);
/// types_module
/// Specify whether the matrix is stored sorted or not.
///
/// # Details
///
/// The [`rocsparse_storage_mode`] indicates whether the matrix is stored as sorted or not.
/// For a given [`rocsparse_mat_descr`], the [`rocsparse_storage_mode`] can be set
/// using `rocsparse_set_mat_storage_mode()`. The current [`rocsparse_storage_mode`] of a
/// matrix can be obtained by `rocsparse_get_mat_storage_mode()`.
pub use self::rocsparse_storage_mode_ as rocsparse_storage_mode;
impl rocsparse_action_ {
    /// Operate only on indices.
    pub const rocsparse_action_symbolic: rocsparse_action_ = rocsparse_action_(0);
    /// Operate on data and indices.
    pub const rocsparse_action_numeric: rocsparse_action_ = rocsparse_action_(1);
}
#[repr(transparent)]
/// types_module
/// Specify where the operation is performed on.
///
/// # Details
///
/// The [`rocsparse_action`] indicates whether the operation is performed on the full
/// matrix or only on the sparsity pattern of the matrix.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_action_(pub ::core::ffi::c_int);
/// types_module
/// Specify where the operation is performed on.
///
/// # Details
///
/// The [`rocsparse_action`] indicates whether the operation is performed on the full
/// matrix or only on the sparsity pattern of the matrix.
pub use self::rocsparse_action_ as rocsparse_action;
impl rocsparse_direction_ {
    /// Parse the matrix by rows.
    pub const rocsparse_direction_row: rocsparse_direction_ = rocsparse_direction_(0);
    /// Parse the matrix by columns.
    pub const rocsparse_direction_column: rocsparse_direction_ = rocsparse_direction_(1);
}
#[repr(transparent)]
/// types_module
/// Specify the matrix direction.
///
/// # Details
///
/// The [`rocsparse_direction`] indicates whether a dense matrix should be parsed by
/// rows or by columns, assuming column-major storage.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_direction_(pub ::core::ffi::c_int);
/// types_module
/// Specify the matrix direction.
///
/// # Details
///
/// The [`rocsparse_direction`] indicates whether a dense matrix should be parsed by
/// rows or by columns, assuming column-major storage.
pub use self::rocsparse_direction_ as rocsparse_direction;
impl rocsparse_hyb_partition_ {
    /// Automatically decide on ELL nnz per row.
    pub const rocsparse_hyb_partition_auto: rocsparse_hyb_partition_ = rocsparse_hyb_partition_(0);
    /// User-provided ELL nnz per row.
    pub const rocsparse_hyb_partition_user: rocsparse_hyb_partition_ = rocsparse_hyb_partition_(1);
    /// Max ELL nnz per row, no COO part.
    pub const rocsparse_hyb_partition_max: rocsparse_hyb_partition_ = rocsparse_hyb_partition_(2);
}
#[repr(transparent)]
/// types_module
/// HYB matrix partitioning type.
///
/// # Details
///
/// The [`rocsparse_hyb_partition`] type indicates how the hybrid format partitioning
/// between COO and ELL storage formats is performed.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_hyb_partition_(pub ::core::ffi::c_int);
/// types_module
/// HYB matrix partitioning type.
///
/// # Details
///
/// The [`rocsparse_hyb_partition`] type indicates how the hybrid format partitioning
/// between COO and ELL storage formats is performed.
pub use self::rocsparse_hyb_partition_ as rocsparse_hyb_partition;
impl rocsparse_analysis_policy_ {
    /// Try to reuse meta data.
    pub const rocsparse_analysis_policy_reuse: rocsparse_analysis_policy_ =
        rocsparse_analysis_policy_(0);
    /// Force to rebuild meta data.
    pub const rocsparse_analysis_policy_force: rocsparse_analysis_policy_ =
        rocsparse_analysis_policy_(1);
}
#[repr(transparent)]
/// types_module
/// Specify policy in analysis functions.
///
/// # Details
///
/// The [`rocsparse_analysis_policy`] specifies whether gathered analysis data should be
/// reused or not. If meta data from, for example, a previous [`rocsparse_scsrilu0_analysis`]
/// \"`rocsparse_Xcsrilu0_analysis()`\" call is available, it can be reused for subsequent calls to, for example,
/// [`rocsparse_scsrsv_analysis`] \"`rocsparse_Xcsrsv_analysis()`\" and greatly improve performance
/// of the analysis function.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_analysis_policy_(pub ::core::ffi::c_int);
/// types_module
/// Specify policy in analysis functions.
///
/// # Details
///
/// The [`rocsparse_analysis_policy`] specifies whether gathered analysis data should be
/// reused or not. If meta data from, for example, a previous [`rocsparse_scsrilu0_analysis`]
/// \"`rocsparse_Xcsrilu0_analysis()`\" call is available, it can be reused for subsequent calls to, for example,
/// [`rocsparse_scsrsv_analysis`] \"`rocsparse_Xcsrsv_analysis()`\" and greatly improve performance
/// of the analysis function.
pub use self::rocsparse_analysis_policy_ as rocsparse_analysis_policy;
impl rocsparse_solve_policy_ {
    /// Automatically decide on level information.
    pub const rocsparse_solve_policy_auto: rocsparse_solve_policy_ = rocsparse_solve_policy_(0);
}
#[repr(transparent)]
/// types_module
/// Specify policy in triangular solvers and factorizations.
///
/// # Details
///
/// This is a placeholder.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_solve_policy_(pub ::core::ffi::c_int);
/// types_module
/// Specify policy in triangular solvers and factorizations.
///
/// # Details
///
/// This is a placeholder.
pub use self::rocsparse_solve_policy_ as rocsparse_solve_policy;
impl rocsparse_pointer_mode_ {
    /// Scalar pointers are in host memory.
    pub const rocsparse_pointer_mode_host: rocsparse_pointer_mode_ = rocsparse_pointer_mode_(0);
    /// Scalar pointers are in device memory.
    pub const rocsparse_pointer_mode_device: rocsparse_pointer_mode_ = rocsparse_pointer_mode_(1);
}
#[repr(transparent)]
/// types_module
/// Indicates if the pointer is a device pointer or host pointer.
///
/// # Details
///
/// The [`rocsparse_pointer_mode`] indicates whether scalar values are passed by
/// reference on the host or device. The [`rocsparse_pointer_mode`] can be changed by
/// `rocsparse_set_pointer_mode()`. The current pointer mode in use can be obtained by
/// `rocsparse_get_pointer_mode()`.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_pointer_mode_(pub ::core::ffi::c_int);
/// types_module
/// Indicates if the pointer is a device pointer or host pointer.
///
/// # Details
///
/// The [`rocsparse_pointer_mode`] indicates whether scalar values are passed by
/// reference on the host or device. The [`rocsparse_pointer_mode`] can be changed by
/// `rocsparse_set_pointer_mode()`. The current pointer mode in use can be obtained by
/// `rocsparse_get_pointer_mode()`.
pub use self::rocsparse_pointer_mode_ as rocsparse_pointer_mode;
impl rocsparse_layer_mode {
    /// Layer is not active.
    pub const rocsparse_layer_mode_none: rocsparse_layer_mode = rocsparse_layer_mode(0);
    /// Layer is in logging mode.
    pub const rocsparse_layer_mode_log_trace: rocsparse_layer_mode = rocsparse_layer_mode(1);
    /// Layer is in benchmarking mode (deprecated).
    pub const rocsparse_layer_mode_log_bench: rocsparse_layer_mode = rocsparse_layer_mode(2);
    /// Layer is in debug mode.
    pub const rocsparse_layer_mode_log_debug: rocsparse_layer_mode = rocsparse_layer_mode(4);
}
#[repr(transparent)]
/// types_module
/// Indicates if the layer is active through the use of a bitmask.
///
/// # Details
///
/// The [`rocsparse_layer_mode`] bit mask indicates the logging characteristics.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_layer_mode(pub ::core::ffi::c_int);
impl rocsparse_status_ {
    /// success.
    pub const rocsparse_status_success: rocsparse_status_ = rocsparse_status_(0);
    /// handle not initialized, invalid, or null.
    pub const rocsparse_status_invalid_handle: rocsparse_status_ = rocsparse_status_(1);
    /// function is not implemented.
    pub const rocsparse_status_not_implemented: rocsparse_status_ = rocsparse_status_(2);
    /// invalid pointer parameter.
    pub const rocsparse_status_invalid_pointer: rocsparse_status_ = rocsparse_status_(3);
    /// invalid size parameter.
    pub const rocsparse_status_invalid_size: rocsparse_status_ = rocsparse_status_(4);
    /// failed memory allocation, copy or dealloc.
    pub const rocsparse_status_memory_error: rocsparse_status_ = rocsparse_status_(5);
    /// other internal library failure.
    pub const rocsparse_status_internal_error: rocsparse_status_ = rocsparse_status_(6);
    /// invalid value parameter.
    pub const rocsparse_status_invalid_value: rocsparse_status_ = rocsparse_status_(7);
    /// device arch is not supported.
    pub const rocsparse_status_arch_mismatch: rocsparse_status_ = rocsparse_status_(8);
    /// encountered zero pivot.
    pub const rocsparse_status_zero_pivot: rocsparse_status_ = rocsparse_status_(9);
    /// descriptor has not been initialized.
    pub const rocsparse_status_not_initialized: rocsparse_status_ = rocsparse_status_(10);
    /// index types do not match.
    pub const rocsparse_status_type_mismatch: rocsparse_status_ = rocsparse_status_(11);
    /// sorted storage required.
    pub const rocsparse_status_requires_sorted_storage: rocsparse_status_ = rocsparse_status_(12);
    /// exception being thrown.
    pub const rocsparse_status_thrown_exception: rocsparse_status_ = rocsparse_status_(13);
    /// Nothing preventing the function to proceed
    pub const rocsparse_status_continue: rocsparse_status_ = rocsparse_status_(14);
}
#[repr(transparent)]
/// types_module
/// List of rocSPARSE status codes definition.
///
/// # Details
///
/// This is a list of the [`rocsparse_status`] types that are used by the rocSPARSE
/// library.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_status_(pub ::core::ffi::c_int);
/// types_module
/// List of rocSPARSE status codes definition.
///
/// # Details
///
/// This is a list of the [`rocsparse_status`] types that are used by the rocSPARSE
/// library.
pub use self::rocsparse_status_ as rocsparse_status;
impl rocsparse_data_status_ {
    /// Success.
    pub const rocsparse_data_status_success: rocsparse_data_status_ = rocsparse_data_status_(0);
    /// An inf value detected.
    pub const rocsparse_data_status_inf: rocsparse_data_status_ = rocsparse_data_status_(1);
    /// A nan value detected.
    pub const rocsparse_data_status_nan: rocsparse_data_status_ = rocsparse_data_status_(2);
    /// An invalid row pointer offset detected.
    pub const rocsparse_data_status_invalid_offset_ptr: rocsparse_data_status_ =
        rocsparse_data_status_(3);
    /// An invalid row index detected.
    pub const rocsparse_data_status_invalid_index: rocsparse_data_status_ =
        rocsparse_data_status_(4);
    /// Duplicate indices detected.
    pub const rocsparse_data_status_duplicate_entry: rocsparse_data_status_ =
        rocsparse_data_status_(5);
    /// Incorrect sorting detected.
    pub const rocsparse_data_status_invalid_sorting: rocsparse_data_status_ =
        rocsparse_data_status_(6);
    /// Incorrect fill mode detected.
    pub const rocsparse_data_status_invalid_fill: rocsparse_data_status_ =
        rocsparse_data_status_(7);
}
#[repr(transparent)]
/// types_module
/// List of rocSPARSE data status code definitions.
///
/// # Details
///
/// This is a list of the [`rocsparse_data_status`] types that are used by the rocSPARSE
/// library in the matrix check routines.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_data_status_(pub ::core::ffi::c_int);
/// types_module
/// List of rocSPARSE data status code definitions.
///
/// # Details
///
/// This is a list of the [`rocsparse_data_status`] types that are used by the rocSPARSE
/// library in the matrix check routines.
pub use self::rocsparse_data_status_ as rocsparse_data_status;
impl rocsparse_indextype_ {
    /// 32-bit signed integer.
    pub const rocsparse_indextype_i32: rocsparse_indextype_ = rocsparse_indextype_(2);
    /// 64-bit signed integer.
    pub const rocsparse_indextype_i64: rocsparse_indextype_ = rocsparse_indextype_(3);
}
#[repr(transparent)]
/// types_module
/// List of rocSPARSE index types.
///
/// # Details
///
/// Indicates the index width of a rocSPARSE index type.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_indextype_(pub ::core::ffi::c_int);
/// types_module
/// List of rocSPARSE index types.
///
/// # Details
///
/// Indicates the index width of a rocSPARSE index type.
pub use self::rocsparse_indextype_ as rocsparse_indextype;
impl rocsparse_datatype_ {
    /// 16-bit floating point, real.
    pub const rocsparse_datatype_f16_r: rocsparse_datatype_ = rocsparse_datatype_(150);
    /// 32-bit floating point, real.
    pub const rocsparse_datatype_f32_r: rocsparse_datatype_ = rocsparse_datatype_(151);
    /// 64-bit floating point, real.
    pub const rocsparse_datatype_f64_r: rocsparse_datatype_ = rocsparse_datatype_(152);
    /// 32-bit floating point, complex.
    pub const rocsparse_datatype_f32_c: rocsparse_datatype_ = rocsparse_datatype_(154);
    /// 64-bit floating point, complex.
    pub const rocsparse_datatype_f64_c: rocsparse_datatype_ = rocsparse_datatype_(155);
    ///  8-bit signed integer, real
    pub const rocsparse_datatype_i8_r: rocsparse_datatype_ = rocsparse_datatype_(160);
    ///  8-bit unsigned integer, real
    pub const rocsparse_datatype_u8_r: rocsparse_datatype_ = rocsparse_datatype_(161);
    /// 32-bit signed integer, real
    pub const rocsparse_datatype_i32_r: rocsparse_datatype_ = rocsparse_datatype_(162);
    /// 32-bit unsigned integer, real
    pub const rocsparse_datatype_u32_r: rocsparse_datatype_ = rocsparse_datatype_(163);
    /// 16-bit brain floating point, real
    pub const rocsparse_datatype_bf16_r: rocsparse_datatype_ = rocsparse_datatype_(168);
}
#[repr(transparent)]
/// types_module
/// List of rocSPARSE data types.
///
/// # Details
///
/// Indicates the precision width of data stored in a rocSPARSE type.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_datatype_(pub ::core::ffi::c_int);
/// types_module
/// List of rocSPARSE data types.
///
/// # Details
///
/// Indicates the precision width of data stored in a rocSPARSE type.
pub use self::rocsparse_datatype_ as rocsparse_datatype;
impl rocsparse_format_ {
    /// COO sparse matrix format.
    pub const rocsparse_format_coo: rocsparse_format_ = rocsparse_format_(0);
    /// COO AoS sparse matrix format.
    pub const rocsparse_format_coo_aos: rocsparse_format_ = rocsparse_format_(1);
    /// CSR sparse matrix format.
    pub const rocsparse_format_csr: rocsparse_format_ = rocsparse_format_(2);
    /// CSC sparse matrix format.
    pub const rocsparse_format_csc: rocsparse_format_ = rocsparse_format_(3);
    /// ELL sparse matrix format.
    pub const rocsparse_format_ell: rocsparse_format_ = rocsparse_format_(4);
    /// Blocked ELL sparse matrix format.
    pub const rocsparse_format_bell: rocsparse_format_ = rocsparse_format_(5);
    /// BSR sparse matrix format.
    pub const rocsparse_format_bsr: rocsparse_format_ = rocsparse_format_(6);
    /// Sliced ELL sparse matrix format.
    pub const rocsparse_format_sell: rocsparse_format_ = rocsparse_format_(7);
}
#[repr(transparent)]
/// types_module
/// List of sparse matrix formats.
///
/// # Details
///
/// This is a list of supported [`rocsparse_format`] types that are used to describe a
/// sparse matrix.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_format_(pub ::core::ffi::c_int);
/// types_module
/// List of sparse matrix formats.
///
/// # Details
///
/// This is a list of supported [`rocsparse_format`] types that are used to describe a
/// sparse matrix.
pub use self::rocsparse_format_ as rocsparse_format;
impl rocsparse_order_ {
    /// Row major.
    pub const rocsparse_order_row: rocsparse_order_ = rocsparse_order_(0);
    /// Column major.
    pub const rocsparse_order_column: rocsparse_order_ = rocsparse_order_(1);
}
#[repr(transparent)]
/// types_module
/// List of dense matrix ordering.
///
/// # Details
///
/// This is a list of supported [`rocsparse_order`] types that are used to describe the
/// memory layout of a dense matrix.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_order_(pub ::core::ffi::c_int);
/// types_module
/// List of dense matrix ordering.
///
/// # Details
///
/// This is a list of supported [`rocsparse_order`] types that are used to describe the
/// memory layout of a dense matrix.
pub use self::rocsparse_order_ as rocsparse_order;
impl rocsparse_spmat_attribute_ {
    /// Fill mode attribute.
    pub const rocsparse_spmat_fill_mode: rocsparse_spmat_attribute_ = rocsparse_spmat_attribute_(0);
    /// Diag type attribute.
    pub const rocsparse_spmat_diag_type: rocsparse_spmat_attribute_ = rocsparse_spmat_attribute_(1);
    /// Matrix type attribute.
    pub const rocsparse_spmat_matrix_type: rocsparse_spmat_attribute_ =
        rocsparse_spmat_attribute_(2);
    /// Matrix storage attribute.
    pub const rocsparse_spmat_storage_mode: rocsparse_spmat_attribute_ =
        rocsparse_spmat_attribute_(3);
}
#[repr(transparent)]
/// types_module
/// List of sparse matrix attributes.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spmat_attribute_(pub ::core::ffi::c_int);
/// types_module
/// List of sparse matrix attributes.
pub use self::rocsparse_spmat_attribute_ as rocsparse_spmat_attribute;
impl rocsparse_sparse_to_sparse_alg_ {
    pub const rocsparse_sparse_to_sparse_alg_default: rocsparse_sparse_to_sparse_alg_ =
        rocsparse_sparse_to_sparse_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of sparse-to-sparse algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sparse_to_sparse_alg`] types that are used to perform
/// sparse-to-sparse conversion.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sparse_to_sparse_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of sparse-to-sparse algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sparse_to_sparse_alg`] types that are used to perform
/// sparse-to-sparse conversion.
pub use self::rocsparse_sparse_to_sparse_alg_ as rocsparse_sparse_to_sparse_alg;
impl rocsparse_sparse_to_sparse_stage_ {
    /// Data analysis.
    pub const rocsparse_sparse_to_sparse_stage_analysis: rocsparse_sparse_to_sparse_stage_ =
        rocsparse_sparse_to_sparse_stage_(0);
    /// Performs the actual conversion.
    pub const rocsparse_sparse_to_sparse_stage_compute: rocsparse_sparse_to_sparse_stage_ =
        rocsparse_sparse_to_sparse_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of sparse-to-sparse stages.
///
/// # Details
///
/// This is a list of possible stages during sparse-to-sparse conversion. The typical order is
/// [`rocsparse_sparse_to_sparse_stage_analysis`], then [`rocsparse_sparse_to_sparse_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sparse_to_sparse_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of sparse-to-sparse stages.
///
/// # Details
///
/// This is a list of possible stages during sparse-to-sparse conversion. The typical order is
/// [`rocsparse_sparse_to_sparse_stage_analysis`], then [`rocsparse_sparse_to_sparse_stage_compute`].
pub use self::rocsparse_sparse_to_sparse_stage_ as rocsparse_sparse_to_sparse_stage;
impl rocsparse_extract_alg_ {
    /// Default extract algorithm for the given format.
    pub const rocsparse_extract_alg_default: rocsparse_extract_alg_ = rocsparse_extract_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of extract algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_extract_alg`] types that are used to perform
/// the submatrix extraction.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_extract_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of extract algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_extract_alg`] types that are used to perform
/// the submatrix extraction.
pub use self::rocsparse_extract_alg_ as rocsparse_extract_alg;
impl rocsparse_extract_stage_ {
    /// Data analysis.
    pub const rocsparse_extract_stage_analysis: rocsparse_extract_stage_ =
        rocsparse_extract_stage_(0);
    /// Performs the actual extraction.
    pub const rocsparse_extract_stage_compute: rocsparse_extract_stage_ =
        rocsparse_extract_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of extract stages.
///
/// # Details
///
/// The analysis [`rocsparse_extract_stage_analysis`] must be done before the first call of the calculation function [`rocsparse_extract_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_extract_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of extract stages.
///
/// # Details
///
/// The analysis [`rocsparse_extract_stage_analysis`] must be done before the first call of the calculation function [`rocsparse_extract_stage_compute`].
pub use self::rocsparse_extract_stage_ as rocsparse_extract_stage;
impl rocsparse_itilu0_alg_ {
    /// Asynchronous ITILU0 algorithm with in-place storage.
    pub const rocsparse_itilu0_alg_default: rocsparse_itilu0_alg_ = rocsparse_itilu0_alg_(0);
    pub const rocsparse_itilu0_alg_async_inplace: rocsparse_itilu0_alg_ = rocsparse_itilu0_alg_(1);
    pub const rocsparse_itilu0_alg_async_split: rocsparse_itilu0_alg_ = rocsparse_itilu0_alg_(2);
    pub const rocsparse_itilu0_alg_sync_split: rocsparse_itilu0_alg_ = rocsparse_itilu0_alg_(3);
    pub const rocsparse_itilu0_alg_sync_split_fusion: rocsparse_itilu0_alg_ =
        rocsparse_itilu0_alg_(4);
}
#[repr(transparent)]
/// types_module
/// List of Iterative ILU0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_itilu0_alg`] types that are used to perform
/// the iterative ILU0 algorithm.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_itilu0_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of Iterative ILU0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_itilu0_alg`] types that are used to perform
/// the iterative ILU0 algorithm.
pub use self::rocsparse_itilu0_alg_ as rocsparse_itilu0_alg;
impl rocsparse_itilu0_option_ {
    /// Compute a stopping criteria.
    pub const rocsparse_itilu0_option_verbose: rocsparse_itilu0_option_ =
        rocsparse_itilu0_option_(1);
    /// Compute a stopping criteria.
    pub const rocsparse_itilu0_option_stopping_criteria: rocsparse_itilu0_option_ =
        rocsparse_itilu0_option_(2);
    /// Compute correction.
    pub const rocsparse_itilu0_option_compute_nrm_correction: rocsparse_itilu0_option_ =
        rocsparse_itilu0_option_(4);
    /// Compute residual.
    pub const rocsparse_itilu0_option_compute_nrm_residual: rocsparse_itilu0_option_ =
        rocsparse_itilu0_option_(8);
    /// Log convergence history.
    pub const rocsparse_itilu0_option_convergence_history: rocsparse_itilu0_option_ =
        rocsparse_itilu0_option_(16);
    /// Use internal coordinate format.
    pub const rocsparse_itilu0_option_coo_format: rocsparse_itilu0_option_ =
        rocsparse_itilu0_option_(32);
}
#[repr(transparent)]
/// types_module
/// List of iterative ILU0 options.
///
/// # Details
///
/// This is a list of supported [`rocsparse_itilu0_option`] options that are used to perform
/// the iterative ILU0 algorithm.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_itilu0_option_(pub ::core::ffi::c_int);
/// types_module
/// List of iterative ILU0 options.
///
/// # Details
///
/// This is a list of supported [`rocsparse_itilu0_option`] options that are used to perform
/// the iterative ILU0 algorithm.
pub use self::rocsparse_itilu0_option_ as rocsparse_itilu0_option;
impl rocsparse_gtsv_interleaved_alg_ {
    pub const rocsparse_gtsv_interleaved_alg_default: rocsparse_gtsv_interleaved_alg_ =
        rocsparse_gtsv_interleaved_alg_(0);
    pub const rocsparse_gtsv_interleaved_alg_thomas: rocsparse_gtsv_interleaved_alg_ =
        rocsparse_gtsv_interleaved_alg_(1);
    pub const rocsparse_gtsv_interleaved_alg_lu: rocsparse_gtsv_interleaved_alg_ =
        rocsparse_gtsv_interleaved_alg_(2);
    pub const rocsparse_gtsv_interleaved_alg_qr: rocsparse_gtsv_interleaved_alg_ =
        rocsparse_gtsv_interleaved_alg_(3);
}
#[repr(transparent)]
/// types_module
/// List of interleaved gtsv algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_gtsv_interleaved_alg`] types that are used to perform
/// interleaved tridiagonal solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_gtsv_interleaved_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of interleaved gtsv algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_gtsv_interleaved_alg`] types that are used to perform
/// interleaved tridiagonal solve.
pub use self::rocsparse_gtsv_interleaved_alg_ as rocsparse_gtsv_interleaved_alg;
impl rocsparse_check_spmat_stage_ {
    /// Returns the required buffer size.
    pub const rocsparse_check_spmat_stage_buffer_size: rocsparse_check_spmat_stage_ =
        rocsparse_check_spmat_stage_(0);
    /// Performs check.
    pub const rocsparse_check_spmat_stage_compute: rocsparse_check_spmat_stage_ =
        rocsparse_check_spmat_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of check matrix stages.
///
/// # Details
///
/// This is a list of possible stages during check matrix computation. The typical order is
/// [`rocsparse_check_spmat_stage_buffer_size`], then [`rocsparse_check_spmat_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_check_spmat_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of check matrix stages.
///
/// # Details
///
/// This is a list of possible stages during check matrix computation. The typical order is
/// [`rocsparse_check_spmat_stage_buffer_size`], then [`rocsparse_check_spmat_stage_compute`].
pub use self::rocsparse_check_spmat_stage_ as rocsparse_check_spmat_stage;
impl rocsparse_spmv_input_ {
    /// Select algorithm for input on a SpMV descriptor.
    pub const rocsparse_spmv_input_alg: rocsparse_spmv_input_ = rocsparse_spmv_input_(0);
    /// Select matrix transpose operation for input on a SpMV descriptor.
    pub const rocsparse_spmv_input_operation: rocsparse_spmv_input_ = rocsparse_spmv_input_(1);
    /// Select scalar datatype for input on a SpMV descriptor.
    pub const rocsparse_spmv_input_scalar_datatype: rocsparse_spmv_input_ =
        rocsparse_spmv_input_(2);
    /// Select compute datatype for input on a SpMV descriptor.
    pub const rocsparse_spmv_input_compute_datatype: rocsparse_spmv_input_ =
        rocsparse_spmv_input_(3);
    /// Configure usage of starting block IDs for non-zero split.
    pub const rocsparse_spmv_input_nnz_use_starting_block_ids: rocsparse_spmv_input_ =
        rocsparse_spmv_input_(4);
    /// Enable/disable extra vectors computation for SpMV descriptor.
    pub const rocsparse_spmv_input_enable_extra: rocsparse_spmv_input_ = rocsparse_spmv_input_(5);
}
#[repr(transparent)]
/// types_module
/// List of inputs to the SpMV descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpMV descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spmv_input_(pub ::core::ffi::c_int);
/// types_module
/// List of inputs to the SpMV descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpMV descriptor.
pub use self::rocsparse_spmv_input_ as rocsparse_spmv_input;
impl rocsparse_v2_spmv_stage_ {
    /// Analysis of the data.
    pub const rocsparse_v2_spmv_stage_analysis: rocsparse_v2_spmv_stage_ =
        rocsparse_v2_spmv_stage_(0);
    /// Performs the actual SpMV computation.
    pub const rocsparse_v2_spmv_stage_compute: rocsparse_v2_spmv_stage_ =
        rocsparse_v2_spmv_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of SpMV-Version2 stages.
///
/// # Details
///
/// This is a list of possible stages during SpMV-Version2 computation.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_v2_spmv_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpMV-Version2 stages.
///
/// # Details
///
/// This is a list of possible stages during SpMV-Version2 computation.
pub use self::rocsparse_v2_spmv_stage_ as rocsparse_v2_spmv_stage;
impl rocsparse_spmv_stage_ {
    /// Returns the required buffer size.
    pub const rocsparse_spmv_stage_buffer_size: rocsparse_spmv_stage_ = rocsparse_spmv_stage_(1);
    /// Preprocess data.
    pub const rocsparse_spmv_stage_preprocess: rocsparse_spmv_stage_ = rocsparse_spmv_stage_(2);
    /// Performs the actual SpMV computation.
    pub const rocsparse_spmv_stage_compute: rocsparse_spmv_stage_ = rocsparse_spmv_stage_(3);
}
#[repr(transparent)]
/// types_module
/// List of SpMV stages.
///
/// # Details
///
/// This is a list of possible stages during SpMV computation. The typical order is
/// [`rocsparse_spmv_stage_buffer_size`], [`rocsparse_spmv_stage_preprocess`], and [`rocsparse_spmv_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spmv_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpMV stages.
///
/// # Details
///
/// This is a list of possible stages during SpMV computation. The typical order is
/// [`rocsparse_spmv_stage_buffer_size`], [`rocsparse_spmv_stage_preprocess`], and [`rocsparse_spmv_stage_compute`].
pub use self::rocsparse_spmv_stage_ as rocsparse_spmv_stage;
impl rocsparse_spmv_alg_ {
    /// Default SpMV algorithm for the given format.
    pub const rocsparse_spmv_alg_default: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(0);
    /// COO SpMV algorithm 1 (segmented) for COO matrices.
    pub const rocsparse_spmv_alg_coo: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(1);
    /// CSR SpMV algorithm 1 (adaptive) for CSR matrices.
    pub const rocsparse_spmv_alg_csr_adaptive: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(2);
    /// CSR SpMV algorithm 2 (rowsplit) for CSR matrices.
    pub const rocsparse_spmv_alg_csr_rowsplit: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(3);
    /// ELL SpMV algorithm for ELL matrices.
    pub const rocsparse_spmv_alg_ell: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(4);
    /// COO SpMV algorithm 2 (atomic) for COO matrices.
    pub const rocsparse_spmv_alg_coo_atomic: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(5);
    /// BSR SpMV algorithm 1 for BSR matrices.
    pub const rocsparse_spmv_alg_bsr: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(6);
    /// CSR SpMV algorithm 3 (LRB) for CSR matrices.
    pub const rocsparse_spmv_alg_csr_lrb: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(7);
    /// CSR SpMV algorithm 4 (nnzsplit) for CSR matrices.
    pub const rocsparse_spmv_alg_csr_nnzsplit: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(8);
    /// SLICED ELL SpMV algorithm for SLICED ELL matrices.
    pub const rocsparse_spmv_alg_sell: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(9);
    pub const rocsparse_spmv_alg_csr_stream: rocsparse_spmv_alg_ = rocsparse_spmv_alg_(3);
}
#[repr(transparent)]
/// types_module
/// List of SpMV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spmv_alg`] types that are used to perform
/// matrix vector product.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spmv_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpMV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spmv_alg`] types that are used to perform
/// matrix vector product.
pub use self::rocsparse_spmv_alg_ as rocsparse_spmv_alg;
impl rocsparse_spsv_alg_ {
    /// Default SpSV algorithm for the given format.
    pub const rocsparse_spsv_alg_default: rocsparse_spsv_alg_ = rocsparse_spsv_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpSV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spsv_alg`] types that are used to perform
/// triangular solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spsv_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpSV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spsv_alg`] types that are used to perform
/// triangular solve.
pub use self::rocsparse_spsv_alg_ as rocsparse_spsv_alg;
impl rocsparse_spsv_stage_ {
    /// Returns the required buffer size.
    pub const rocsparse_spsv_stage_buffer_size: rocsparse_spsv_stage_ = rocsparse_spsv_stage_(1);
    /// Preprocess data.
    pub const rocsparse_spsv_stage_preprocess: rocsparse_spsv_stage_ = rocsparse_spsv_stage_(2);
    /// Performs the actual SpSV computation.
    pub const rocsparse_spsv_stage_compute: rocsparse_spsv_stage_ = rocsparse_spsv_stage_(3);
}
#[repr(transparent)]
/// types_module
/// List of SpSV stages.
///
/// # Details
///
/// This is a list of possible stages during SpSV computation. The typical order is
/// [`rocsparse_spsv_stage_buffer_size`], [`rocsparse_spsv_stage_preprocess`], and [`rocsparse_spsv_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spsv_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpSV stages.
///
/// # Details
///
/// This is a list of possible stages during SpSV computation. The typical order is
/// [`rocsparse_spsv_stage_buffer_size`], [`rocsparse_spsv_stage_preprocess`], and [`rocsparse_spsv_stage_compute`].
pub use self::rocsparse_spsv_stage_ as rocsparse_spsv_stage;
impl rocsparse_spitsv_alg_ {
    /// Default SpITSV algorithm for the given format.
    pub const rocsparse_spitsv_alg_default: rocsparse_spitsv_alg_ = rocsparse_spitsv_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpITSV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spitsv_alg`] types that are used to perform
/// triangular solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spitsv_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpITSV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spitsv_alg`] types that are used to perform
/// triangular solve.
pub use self::rocsparse_spitsv_alg_ as rocsparse_spitsv_alg;
impl rocsparse_spitsv_stage_ {
    /// Returns the required buffer size.
    pub const rocsparse_spitsv_stage_buffer_size: rocsparse_spitsv_stage_ =
        rocsparse_spitsv_stage_(1);
    /// Preprocess data.
    pub const rocsparse_spitsv_stage_preprocess: rocsparse_spitsv_stage_ =
        rocsparse_spitsv_stage_(2);
    /// Performs the actual SpITSV computation.
    pub const rocsparse_spitsv_stage_compute: rocsparse_spitsv_stage_ = rocsparse_spitsv_stage_(3);
}
#[repr(transparent)]
/// types_module
/// List of SpITSV stages.
///
/// # Details
///
/// This is a list of possible stages during SpITSV computation. The typical order is
/// [`rocsparse_spitsv_stage_buffer_size`], [`rocsparse_spitsv_stage_preprocess`], and [`rocsparse_spitsv_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spitsv_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpITSV stages.
///
/// # Details
///
/// This is a list of possible stages during SpITSV computation. The typical order is
/// [`rocsparse_spitsv_stage_buffer_size`], [`rocsparse_spitsv_stage_preprocess`], and [`rocsparse_spitsv_stage_compute`].
pub use self::rocsparse_spitsv_stage_ as rocsparse_spitsv_stage;
impl rocsparse_spsm_alg_ {
    /// Default SpSM algorithm for the given format.
    pub const rocsparse_spsm_alg_default: rocsparse_spsm_alg_ = rocsparse_spsm_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpSM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spsm_alg`] types that are used to perform
/// triangular solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spsm_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpSM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spsm_alg`] types that are used to perform
/// triangular solve.
pub use self::rocsparse_spsm_alg_ as rocsparse_spsm_alg;
impl rocsparse_spsm_stage_ {
    /// Returns the required buffer size.
    pub const rocsparse_spsm_stage_buffer_size: rocsparse_spsm_stage_ = rocsparse_spsm_stage_(1);
    /// Preprocess data.
    pub const rocsparse_spsm_stage_preprocess: rocsparse_spsm_stage_ = rocsparse_spsm_stage_(2);
    /// Performs the actual SpSM computation.
    pub const rocsparse_spsm_stage_compute: rocsparse_spsm_stage_ = rocsparse_spsm_stage_(3);
}
#[repr(transparent)]
/// types_module
/// List of SpSM stages.
///
/// # Details
///
/// This is a list of possible stages during SpSM computation. The typical order is
/// [`rocsparse_spsm_stage_buffer_size`], [`rocsparse_spsm_stage_preprocess`], and [`rocsparse_spsm_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spsm_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpSM stages.
///
/// # Details
///
/// This is a list of possible stages during SpSM computation. The typical order is
/// [`rocsparse_spsm_stage_buffer_size`], [`rocsparse_spsm_stage_preprocess`], and [`rocsparse_spsm_stage_compute`].
pub use self::rocsparse_spsm_stage_ as rocsparse_spsm_stage;
impl rocsparse_spmm_alg_ {
    /// Default SpMM algorithm for the given format.
    pub const rocsparse_spmm_alg_default: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(0);
    /// SpMM algorithm for the CSR format using row split and shared memory.
    pub const rocsparse_spmm_alg_csr: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(1);
    /// SpMM algorithm for the COO format using segmented scan.
    pub const rocsparse_spmm_alg_coo_segmented: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(2);
    /// SpMM algorithm for the COO format using atomics.
    pub const rocsparse_spmm_alg_coo_atomic: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(3);
    /// SpMM algorithm for the CSR format using row split and shfl.
    pub const rocsparse_spmm_alg_csr_row_split: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(4);
    /// SpMM algorithm for CSR format using the nnz split algorithm. This is the same as \\p rocsparse_spmm_alg_csr_nnz_split.
    pub const rocsparse_spmm_alg_csr_merge: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(5);
    /// SpMM algorithm for the COO format using segmented scan and atomics.
    pub const rocsparse_spmm_alg_coo_segmented_atomic: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(6);
    /// SpMM algorithm for the Blocked ELL format.
    pub const rocsparse_spmm_alg_bell: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(7);
    /// SpMM algorithm for the BSR format.
    pub const rocsparse_spmm_alg_bsr: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(8);
    /// SpMM algorithm for the CSR format using the merge path algorithm.
    pub const rocsparse_spmm_alg_csr_merge_path: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(9);
    pub const rocsparse_spmm_alg_csr_nnz_split: rocsparse_spmm_alg_ = rocsparse_spmm_alg_(5);
}
#[repr(transparent)]
/// types_module
/// List of SpMM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spmm_alg`] types that are used to perform
/// matrix vector product.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spmm_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpMM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spmm_alg`] types that are used to perform
/// matrix vector product.
pub use self::rocsparse_spmm_alg_ as rocsparse_spmm_alg;
impl rocsparse_sddmm_alg_ {
    /// Default sddmm algorithm for the given format.
    pub const rocsparse_sddmm_alg_default: rocsparse_sddmm_alg_ = rocsparse_sddmm_alg_(0);
    pub const rocsparse_sddmm_alg_dense: rocsparse_sddmm_alg_ = rocsparse_sddmm_alg_(1);
}
#[repr(transparent)]
/// types_module
/// List of sddmm algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sddmm_alg`] types that are used to perform
/// matrix vector product.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sddmm_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of sddmm algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sddmm_alg`] types that are used to perform
/// matrix vector product.
pub use self::rocsparse_sddmm_alg_ as rocsparse_sddmm_alg;
impl rocsparse_sparse_to_dense_alg_ {
    pub const rocsparse_sparse_to_dense_alg_default: rocsparse_sparse_to_dense_alg_ =
        rocsparse_sparse_to_dense_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of sparse-to-dense algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sparse_to_dense_alg`] types that are used to perform
/// sparse-to-dense conversion.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sparse_to_dense_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of sparse-to-dense algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sparse_to_dense_alg`] types that are used to perform
/// sparse-to-dense conversion.
pub use self::rocsparse_sparse_to_dense_alg_ as rocsparse_sparse_to_dense_alg;
impl rocsparse_dense_to_sparse_alg_ {
    pub const rocsparse_dense_to_sparse_alg_default: rocsparse_dense_to_sparse_alg_ =
        rocsparse_dense_to_sparse_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of dense-to-sparse algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_dense_to_sparse_alg`] types that are used to perform
/// dense-to-sparse conversion.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_dense_to_sparse_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of dense-to-sparse algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_dense_to_sparse_alg`] types that are used to perform
/// dense-to-sparse conversion.
pub use self::rocsparse_dense_to_sparse_alg_ as rocsparse_dense_to_sparse_alg;
impl rocsparse_spmm_stage_ {
    /// Returns the required buffer size.
    pub const rocsparse_spmm_stage_buffer_size: rocsparse_spmm_stage_ = rocsparse_spmm_stage_(1);
    /// Preprocess data.
    pub const rocsparse_spmm_stage_preprocess: rocsparse_spmm_stage_ = rocsparse_spmm_stage_(2);
    /// Performs the actual SpMM computation.
    pub const rocsparse_spmm_stage_compute: rocsparse_spmm_stage_ = rocsparse_spmm_stage_(3);
}
#[repr(transparent)]
/// types_module
/// List of SpMM stages.
///
/// # Details
///
/// This is a list of possible stages during SpMM computation. The typical order is
/// [`rocsparse_spmm_stage_buffer_size`], [`rocsparse_spmm_stage_preprocess`], and [`rocsparse_spmm_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spmm_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpMM stages.
///
/// # Details
///
/// This is a list of possible stages during SpMM computation. The typical order is
/// [`rocsparse_spmm_stage_buffer_size`], [`rocsparse_spmm_stage_preprocess`], and [`rocsparse_spmm_stage_compute`].
pub use self::rocsparse_spmm_stage_ as rocsparse_spmm_stage;
impl rocsparse_spgemm_stage_ {
    /// Returns the required buffer size.
    pub const rocsparse_spgemm_stage_buffer_size: rocsparse_spgemm_stage_ =
        rocsparse_spgemm_stage_(1);
    /// Computes the number of non-zero entries.
    pub const rocsparse_spgemm_stage_nnz: rocsparse_spgemm_stage_ = rocsparse_spgemm_stage_(2);
    /// Performs the actual SpGEMM computation.
    pub const rocsparse_spgemm_stage_compute: rocsparse_spgemm_stage_ = rocsparse_spgemm_stage_(3);
    /// Performs the actual SpGEMM symbolic computation.
    pub const rocsparse_spgemm_stage_symbolic: rocsparse_spgemm_stage_ = rocsparse_spgemm_stage_(4);
    /// Performs the actual SpGEMM numeric computation.
    pub const rocsparse_spgemm_stage_numeric: rocsparse_spgemm_stage_ = rocsparse_spgemm_stage_(5);
}
#[repr(transparent)]
/// types_module
/// List of SpGEMM stages.
///
/// # Details
///
/// This is a list of possible stages during SpGEMM computation. The typical order is
/// [`rocsparse_spgemm_stage_buffer_size`], [`rocsparse_spgemm_stage_nnz`], and [`rocsparse_spgemm_stage_compute`].
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spgemm_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpGEMM stages.
///
/// # Details
///
/// This is a list of possible stages during SpGEMM computation. The typical order is
/// [`rocsparse_spgemm_stage_buffer_size`], [`rocsparse_spgemm_stage_nnz`], and [`rocsparse_spgemm_stage_compute`].
pub use self::rocsparse_spgemm_stage_ as rocsparse_spgemm_stage;
impl rocsparse_spgemm_alg_ {
    /// Default SpGEMM algorithm for the given format.
    pub const rocsparse_spgemm_alg_default: rocsparse_spgemm_alg_ = rocsparse_spgemm_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpGEMM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spgemm_alg`] types that are used to perform a
/// sparse matrix sparse matrix product.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spgemm_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpGEMM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spgemm_alg`] types that are used to perform a
/// sparse matrix sparse matrix product.
pub use self::rocsparse_spgemm_alg_ as rocsparse_spgemm_alg;
impl rocsparse_singularity_ {
    /// No singularity detected.
    pub const rocsparse_singularity_none: rocsparse_singularity_ = rocsparse_singularity_(0);
    /// The sparsity pattern inherently prevents a full rank, for example, a missing diagonal element.
    pub const rocsparse_singularity_symbolic: rocsparse_singularity_ = rocsparse_singularity_(1);
    /// An exact zero was encountered during numerical calculation.
    pub const rocsparse_singularity_numeric_exact: rocsparse_singularity_ =
        rocsparse_singularity_(2);
    /// A near zero was encountered during numerical calculation, that is, within a given tolerance.
    pub const rocsparse_singularity_numeric_near: rocsparse_singularity_ =
        rocsparse_singularity_(3);
}
#[repr(transparent)]
/// types_module
/// List of singularity types encountered in triangular solves and incomplete factorizations.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_singularity_(pub ::core::ffi::c_int);
/// types_module
/// List of singularity types encountered in triangular solves and incomplete factorizations.
pub use self::rocsparse_singularity_ as rocsparse_singularity;
impl rocsparse_sptrsv_alg_ {
    /// Default SpTRSV algorithm for the given format.
    pub const rocsparse_sptrsv_alg_default: rocsparse_sptrsv_alg_ = rocsparse_sptrsv_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpTRSV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sptrsv_alg`] types that are used to perform
/// triangular solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsv_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpTRSV algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sptrsv_alg`] types that are used to perform
/// triangular solve.
pub use self::rocsparse_sptrsv_alg_ as rocsparse_sptrsv_alg;
impl rocsparse_sptrsv_stage_ {
    /// Analysis.
    pub const rocsparse_sptrsv_stage_analysis: rocsparse_sptrsv_stage_ = rocsparse_sptrsv_stage_(0);
    /// Performs the actual SpTRSV computation.
    pub const rocsparse_sptrsv_stage_compute: rocsparse_sptrsv_stage_ = rocsparse_sptrsv_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of SpTRSV stages.
///
/// # Details
///
/// This is a list of possible stages during SpTRSV computation.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsv_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpTRSV stages.
///
/// # Details
///
/// This is a list of possible stages during SpTRSV computation.
pub use self::rocsparse_sptrsv_stage_ as rocsparse_sptrsv_stage;
impl rocsparse_sptrsv_input_ {
    /// Select algorithm [`rocsparse_sptrsv_alg`] for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_alg: rocsparse_sptrsv_input_ = rocsparse_sptrsv_input_(0);
    /// Select matrix operation [`rocsparse_operation`] for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_operation: rocsparse_sptrsv_input_ =
        rocsparse_sptrsv_input_(1);
    /// Select scalar datatype [`rocsparse_datatype`] for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_scalar_datatype: rocsparse_sptrsv_input_ =
        rocsparse_sptrsv_input_(2);
    /// Select compute datatype [`rocsparse_datatype`] for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_compute_datatype: rocsparse_sptrsv_input_ =
        rocsparse_sptrsv_input_(3);
    /// Select scalar alpha pointer for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_scalar_alpha: rocsparse_sptrsv_input_ =
        rocsparse_sptrsv_input_(4);
    /// Select the analysis policy [`rocsparse_analysis_policy`] for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_analysis_policy: rocsparse_sptrsv_input_ =
        rocsparse_sptrsv_input_(5);
    /// Select the solve mode [`rocsparse_solve_mode`] for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_solve_mode: rocsparse_sptrsv_input_ =
        rocsparse_sptrsv_input_(6);
    /// Select the diagonal modifier [`rocsparse_diagonal_modifier`] for input on a SpTRSV descriptor.
    pub const rocsparse_sptrsv_input_diagonal_modifier: rocsparse_sptrsv_input_ =
        rocsparse_sptrsv_input_(7);
}
#[repr(transparent)]
/// types_module
/// List of inputs to the SpTRSV descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpTRSV descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsv_input_(pub ::core::ffi::c_int);
/// types_module
/// List of inputs to the SpTRSV descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpTRSV descriptor.
pub use self::rocsparse_sptrsv_input_ as rocsparse_sptrsv_input;
impl rocsparse_sptrsv_output_ {
    /// Get zero pivot \\p int64_t based position for output from the SpTRSV descriptor.
    pub const rocsparse_sptrsv_output_zero_pivot_position: rocsparse_sptrsv_output_ =
        rocsparse_sptrsv_output_(0);
    /// Get the type of [`rocsparse_singularity`] detected during SpTRSV calculation for output from the SpTRSV descriptor.
    pub const rocsparse_sptrsv_output_singularity: rocsparse_sptrsv_output_ =
        rocsparse_sptrsv_output_(1);
    /// Get the singularity \\p int64_t based position for output from the SpTRSV descriptor.
    pub const rocsparse_sptrsv_output_singularity_position: rocsparse_sptrsv_output_ =
        rocsparse_sptrsv_output_(2);
}
#[repr(transparent)]
/// types_module
/// List of outputs to SpTRSV descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpTRSV descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsv_output_(pub ::core::ffi::c_int);
/// types_module
/// List of outputs to SpTRSV descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpTRSV descriptor.
pub use self::rocsparse_sptrsv_output_ as rocsparse_sptrsv_output;
impl rocsparse_sptrsm_alg_ {
    /// Default SpTRSM algorithm for the given format.
    pub const rocsparse_sptrsm_alg_default: rocsparse_sptrsm_alg_ = rocsparse_sptrsm_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpTRSM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sptrsm_alg`] types that are used to perform
/// triangular solve.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsm_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpTRSM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_sptrsm_alg`] types that are used to perform
/// triangular solve.
pub use self::rocsparse_sptrsm_alg_ as rocsparse_sptrsm_alg;
impl rocsparse_sptrsm_stage_ {
    /// Analysis.
    pub const rocsparse_sptrsm_stage_analysis: rocsparse_sptrsm_stage_ = rocsparse_sptrsm_stage_(0);
    /// Performs the actual SpTRSM computation.
    pub const rocsparse_sptrsm_stage_compute: rocsparse_sptrsm_stage_ = rocsparse_sptrsm_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of SpTRSM stages.
///
/// # Details
///
/// This is a list of possible stages during SpTRSM computation.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsm_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpTRSM stages.
///
/// # Details
///
/// This is a list of possible stages during SpTRSM computation.
pub use self::rocsparse_sptrsm_stage_ as rocsparse_sptrsm_stage;
impl rocsparse_sptrsm_input_ {
    /// Select algorithm [`rocsparse_sptrsm_alg`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_alg: rocsparse_sptrsm_input_ = rocsparse_sptrsm_input_(0);
    /// Select matrix A operation [`rocsparse_operation`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_operation_A: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(1);
    /// Select matrix X operation [`rocsparse_operation`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_operation_X: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(2);
    /// Select compute datatype [`rocsparse_datatype`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_compute_datatype: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(3);
    /// Select scalar datatype [`rocsparse_datatype`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_scalar_datatype: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(4);
    /// Select scalar alpha pointer for input on a SpTRSM descriptor. This datatype is used as the compute type.
    pub const rocsparse_sptrsm_input_scalar_alpha: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(5);
    /// Select the analysis policy [`rocsparse_analysis_policy`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_analysis_policy: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(6);
    /// Select the solve mode [`rocsparse_solve_mode`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_solve_mode: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(7);
    /// Select the diagonal modifier [`rocsparse_diagonal_modifier`] for input on a SpTRSM descriptor.
    pub const rocsparse_sptrsm_input_diagonal_modifier: rocsparse_sptrsm_input_ =
        rocsparse_sptrsm_input_(8);
}
#[repr(transparent)]
/// types_module
/// List of inputs to the SpTRSM descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpTRSM descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsm_input_(pub ::core::ffi::c_int);
/// types_module
/// List of inputs to the SpTRSM descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpTRSM descriptor.
pub use self::rocsparse_sptrsm_input_ as rocsparse_sptrsm_input;
impl rocsparse_sptrsm_output_ {
    /// Get zero pivot \\p int64_t based position for output from the SpTRSM descriptor and synchronously return zero_pivot.
    pub const rocsparse_sptrsm_output_zero_pivot_position: rocsparse_sptrsm_output_ =
        rocsparse_sptrsm_output_(0);
}
#[repr(transparent)]
/// types_module
/// List of outputs to SpTRSM descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpTRSM descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_sptrsm_output_(pub ::core::ffi::c_int);
/// types_module
/// List of outputs to SpTRSM descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpTRSM descriptor.
pub use self::rocsparse_sptrsm_output_ as rocsparse_sptrsm_output;
impl rocsparse_spic0_alg_ {
    pub const rocsparse_spic0_alg_default: rocsparse_spic0_alg_ = rocsparse_spic0_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpIC0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spic0_alg`] types that are used to perform the incomplete Cholesky factorization
/// of level 0.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spic0_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpIC0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spic0_alg`] types that are used to perform the incomplete Cholesky factorization
/// of level 0.
pub use self::rocsparse_spic0_alg_ as rocsparse_spic0_alg;
impl rocsparse_spic0_stage_ {
    /// Analysis.
    pub const rocsparse_spic0_stage_analysis: rocsparse_spic0_stage_ = rocsparse_spic0_stage_(0);
    /// Performs the actual SpIC0 computation.
    pub const rocsparse_spic0_stage_compute: rocsparse_spic0_stage_ = rocsparse_spic0_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of SpIC0 stages.
///
/// # Details
///
/// This is a list of possible stages during SpIC0 computation.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spic0_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpIC0 stages.
///
/// # Details
///
/// This is a list of possible stages during SpIC0 computation.
pub use self::rocsparse_spic0_stage_ as rocsparse_spic0_stage;
impl rocsparse_spic0_input_ {
    /// Select algorithm [`rocsparse_spic0_alg`] for input on a SpIC0 descriptor.
    pub const rocsparse_spic0_input_alg: rocsparse_spic0_input_ = rocsparse_spic0_input_(0);
    /// Select the analysis policy [`rocsparse_analysis_policy`] for input on a SpIC0 descriptor.
    pub const rocsparse_spic0_input_analysis_policy: rocsparse_spic0_input_ =
        rocsparse_spic0_input_(1);
    /// Select compute datatype [`rocsparse_datatype`] for input on a SpIC0 descriptor.
    pub const rocsparse_spic0_input_compute_datatype: rocsparse_spic0_input_ =
        rocsparse_spic0_input_(2);
    /// Enable diagonal boosting for input on a SpIC0 descriptor.
    pub const rocsparse_spic0_input_boost_enable: rocsparse_spic0_input_ =
        rocsparse_spic0_input_(3);
    /// Select diagonal boosting tolerance on a SpIC0 descriptor.
    pub const rocsparse_spic0_input_boost_tolerance: rocsparse_spic0_input_ =
        rocsparse_spic0_input_(4);
    /// Select diagonal boosting value on a SpIC0 descriptor.
    pub const rocsparse_spic0_input_boost_value: rocsparse_spic0_input_ = rocsparse_spic0_input_(5);
    /// Select singularity tolerance for input on a SpIC0 descriptor.
    pub const rocsparse_spic0_input_singularity_tolerance: rocsparse_spic0_input_ =
        rocsparse_spic0_input_(6);
}
#[repr(transparent)]
/// types_module
/// List of inputs to the SpIC0 descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpIC0 descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spic0_input_(pub ::core::ffi::c_int);
/// types_module
/// List of inputs to the SpIC0 descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpIC0 descriptor.
pub use self::rocsparse_spic0_input_ as rocsparse_spic0_input;
impl rocsparse_spic0_output_ {
    /// Get the type of [`rocsparse_singularity`] detected during SpIC0 calculation for output from the SpIC0 descriptor.
    pub const rocsparse_spic0_output_singularity: rocsparse_spic0_output_ =
        rocsparse_spic0_output_(0);
    /// Get the singularity \\p int64_t based position for output from the SpIC0 descriptor.
    pub const rocsparse_spic0_output_singularity_position: rocsparse_spic0_output_ =
        rocsparse_spic0_output_(1);
}
#[repr(transparent)]
/// types_module
/// List of outputs to SpIC0 descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpIC0 descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spic0_output_(pub ::core::ffi::c_int);
/// types_module
/// List of outputs to SpIC0 descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpIC0 descriptor.
pub use self::rocsparse_spic0_output_ as rocsparse_spic0_output;
impl rocsparse_spilu0_alg_ {
    pub const rocsparse_spilu0_alg_default: rocsparse_spilu0_alg_ = rocsparse_spilu0_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpILU0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spilu0_alg`] types that are used to perform the incomplete LU factorization
/// of level 0.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spilu0_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpILU0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spilu0_alg`] types that are used to perform the incomplete LU factorization
/// of level 0.
pub use self::rocsparse_spilu0_alg_ as rocsparse_spilu0_alg;
impl rocsparse_spilu0_stage_ {
    /// Analysis.
    pub const rocsparse_spilu0_stage_analysis: rocsparse_spilu0_stage_ = rocsparse_spilu0_stage_(0);
    /// Performs the actual SpILU0 computation.
    pub const rocsparse_spilu0_stage_compute: rocsparse_spilu0_stage_ = rocsparse_spilu0_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of SpILU0 stages.
///
/// # Details
///
/// This is a list of possible stages during SpILU0 computation.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spilu0_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpILU0 stages.
///
/// # Details
///
/// This is a list of possible stages during SpILU0 computation.
pub use self::rocsparse_spilu0_stage_ as rocsparse_spilu0_stage;
impl rocsparse_spilu0_input_ {
    /// Select algorithm [`rocsparse_spilu0_alg`] for input on a SpILU0 descriptor.
    pub const rocsparse_spilu0_input_alg: rocsparse_spilu0_input_ = rocsparse_spilu0_input_(0);
    /// Select the analysis policy [`rocsparse_analysis_policy`] for input on a SpILU0 descriptor.
    pub const rocsparse_spilu0_input_analysis_policy: rocsparse_spilu0_input_ =
        rocsparse_spilu0_input_(1);
    /// Select compute datatype [`rocsparse_datatype`] for input on a SpILU0 descriptor.
    pub const rocsparse_spilu0_input_compute_datatype: rocsparse_spilu0_input_ =
        rocsparse_spilu0_input_(2);
    /// Enable diagonal boosting for input on a SpILU0 descriptor.
    pub const rocsparse_spilu0_input_boost_enable: rocsparse_spilu0_input_ =
        rocsparse_spilu0_input_(3);
    /// Select diagonal boosting tolerance on a SpILU0 descriptor.
    pub const rocsparse_spilu0_input_boost_tolerance: rocsparse_spilu0_input_ =
        rocsparse_spilu0_input_(4);
    /// Select diagonal boosting value on a SpILU0 descriptor.
    pub const rocsparse_spilu0_input_boost_value: rocsparse_spilu0_input_ =
        rocsparse_spilu0_input_(5);
    /// Select singularity tolerance for input on a SpILU0 descriptor.
    pub const rocsparse_spilu0_input_singularity_tolerance: rocsparse_spilu0_input_ =
        rocsparse_spilu0_input_(6);
}
#[repr(transparent)]
/// types_module
/// List of inputs to the SpILU0 descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpILU0 descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spilu0_input_(pub ::core::ffi::c_int);
/// types_module
/// List of inputs to the SpILU0 descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpILU0 descriptor.
pub use self::rocsparse_spilu0_input_ as rocsparse_spilu0_input;
impl rocsparse_spilu0_output_ {
    /// Get the type of [`rocsparse_singularity`] detected during SpILU0 calculation for output from the SpILU0 descriptor.
    pub const rocsparse_spilu0_output_singularity: rocsparse_spilu0_output_ =
        rocsparse_spilu0_output_(0);
    /// Get the singularity \\p int64_t based position for output from the SpILU0 descriptor.
    pub const rocsparse_spilu0_output_singularity_position: rocsparse_spilu0_output_ =
        rocsparse_spilu0_output_(1);
}
#[repr(transparent)]
/// types_module
/// List of outputs to the SpILU0 descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpILU0 descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spilu0_output_(pub ::core::ffi::c_int);
/// types_module
/// List of outputs to the SpILU0 descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpILU0 descriptor.
pub use self::rocsparse_spilu0_output_ as rocsparse_spilu0_output;
impl rocsparse_spildlt0_alg_ {
    pub const rocsparse_spildlt0_alg_default: rocsparse_spildlt0_alg_ = rocsparse_spildlt0_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpILDLT0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spildlt0_alg`] types that are used to perform the incomplete LDL^H factorization
/// of level 0.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spildlt0_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpILDLT0 algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spildlt0_alg`] types that are used to perform the incomplete LDL^H factorization
/// of level 0.
pub use self::rocsparse_spildlt0_alg_ as rocsparse_spildlt0_alg;
impl rocsparse_spildlt0_stage_ {
    /// Analysis.
    pub const rocsparse_spildlt0_stage_analysis: rocsparse_spildlt0_stage_ =
        rocsparse_spildlt0_stage_(0);
    /// Performs the actual SpILDLT0 computation.
    pub const rocsparse_spildlt0_stage_compute: rocsparse_spildlt0_stage_ =
        rocsparse_spildlt0_stage_(1);
}
#[repr(transparent)]
/// types_module
/// List of SpILDLT0 stages.
///
/// # Details
///
/// This is a list of possible stages during SpILDLT0 computation.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spildlt0_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpILDLT0 stages.
///
/// # Details
///
/// This is a list of possible stages during SpILDLT0 computation.
pub use self::rocsparse_spildlt0_stage_ as rocsparse_spildlt0_stage;
impl rocsparse_spildlt0_input_ {
    /// Select algorithm [`rocsparse_spildlt0_alg`] for input on a SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_input_alg: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(0);
    /// Select the analysis policy [`rocsparse_analysis_policy`] for input on a SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_input_analysis_policy: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(1);
    /// Select compute datatype [`rocsparse_datatype`] for input on a SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_input_compute_datatype: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(2);
    /// Enable diagonal boosting for input on a SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_input_boost_enable: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(3);
    /// Select diagonal boosting tolerance on a SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_input_boost_tolerance: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(4);
    /// Select diagonal boosting value on a SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_input_boost_value: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(5);
    /// Select singularity tolerance for input on a SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_input_singularity_tolerance: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(6);
    pub const rocsparse_spildlt0_input_diag: rocsparse_spildlt0_input_ =
        rocsparse_spildlt0_input_(7);
}
#[repr(transparent)]
/// types_module
/// List of inputs to the SpILDLT0 descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpILDLT0 descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spildlt0_input_(pub ::core::ffi::c_int);
/// types_module
/// List of inputs to the SpILDLT0 descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpILDLT0 descriptor.
pub use self::rocsparse_spildlt0_input_ as rocsparse_spildlt0_input;
impl rocsparse_spildlt0_output_ {
    /// Get the type of [`rocsparse_singularity`] detected during SpILDLT0 calculation for output from the SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_output_singularity: rocsparse_spildlt0_output_ =
        rocsparse_spildlt0_output_(0);
    /// Get the singularity \\p int64_t based position for output from the SpILDLT0 descriptor.
    pub const rocsparse_spildlt0_output_singularity_position: rocsparse_spildlt0_output_ =
        rocsparse_spildlt0_output_(1);
}
#[repr(transparent)]
/// types_module
/// List of outputs to the SpILDLT0 descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpILDLT0 descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spildlt0_output_(pub ::core::ffi::c_int);
/// types_module
/// List of outputs to the SpILDLT0 descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpILDLT0 descriptor.
pub use self::rocsparse_spildlt0_output_ as rocsparse_spildlt0_output;
impl rocsparse_spgeam_stage_ {
    /// Computes number of non-zero entries.
    pub const rocsparse_spgeam_stage_analysis: rocsparse_spgeam_stage_ = rocsparse_spgeam_stage_(1);
    /// Performs the actual SpGEAM computation.
    pub const rocsparse_spgeam_stage_compute: rocsparse_spgeam_stage_ = rocsparse_spgeam_stage_(2);
    pub const rocsparse_spgeam_stage_symbolic_analysis: rocsparse_spgeam_stage_ =
        rocsparse_spgeam_stage_(3);
    pub const rocsparse_spgeam_stage_symbolic_compute: rocsparse_spgeam_stage_ =
        rocsparse_spgeam_stage_(4);
    pub const rocsparse_spgeam_stage_numeric_analysis: rocsparse_spgeam_stage_ =
        rocsparse_spgeam_stage_(5);
    pub const rocsparse_spgeam_stage_numeric_compute: rocsparse_spgeam_stage_ =
        rocsparse_spgeam_stage_(6);
}
#[repr(transparent)]
/// types_module
/// List of SpGEAM stages.
///
/// # Details
///
/// This is a list of possible stages during SpGEAM computation. The typical order is
/// \\p rocsparse_spgeam_stage_buffer_size, \\p rocsparse_spgeam_stage_analysis, and \\p rocsparse_spgeam_stage_compute.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spgeam_stage_(pub ::core::ffi::c_int);
/// types_module
/// List of SpGEAM stages.
///
/// # Details
///
/// This is a list of possible stages during SpGEAM computation. The typical order is
/// \\p rocsparse_spgeam_stage_buffer_size, \\p rocsparse_spgeam_stage_analysis, and \\p rocsparse_spgeam_stage_compute.
pub use self::rocsparse_spgeam_stage_ as rocsparse_spgeam_stage;
impl rocsparse_spgeam_input_ {
    /// Select algorithm for input on a SpGEAM descriptor.
    pub const rocsparse_spgeam_input_alg: rocsparse_spgeam_input_ = rocsparse_spgeam_input_(0);
    /// Select scalar data type for input on a SpGEAM descriptor.
    pub const rocsparse_spgeam_input_scalar_datatype: rocsparse_spgeam_input_ =
        rocsparse_spgeam_input_(1);
    /// Select compute data type for input on a SpGEAM descriptor.
    pub const rocsparse_spgeam_input_compute_datatype: rocsparse_spgeam_input_ =
        rocsparse_spgeam_input_(2);
    /// Select A matrix transpose operation for input on a SpGEAM descriptor.
    pub const rocsparse_spgeam_input_operation_A: rocsparse_spgeam_input_ =
        rocsparse_spgeam_input_(3);
    /// Select B matrix transpose operation for input on a SpGEAM descriptor.
    pub const rocsparse_spgeam_input_operation_B: rocsparse_spgeam_input_ =
        rocsparse_spgeam_input_(4);
    /// Select scalar multiplier alpha for input on a SpGEAM descriptor.
    pub const rocsparse_spgeam_input_scalar_alpha: rocsparse_spgeam_input_ =
        rocsparse_spgeam_input_(5);
    /// Select scalar multiplier beta for input on a SpGEAM descriptor.
    pub const rocsparse_spgeam_input_scalar_beta: rocsparse_spgeam_input_ =
        rocsparse_spgeam_input_(6);
}
#[repr(transparent)]
/// types_module
/// List of inputs to the SpGEAM descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpGEAM descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spgeam_input_(pub ::core::ffi::c_int);
/// types_module
/// List of inputs to the SpGEAM descriptor.
///
/// # Details
///
/// This is a list of possible inputs to the SpGEAM descriptor.
pub use self::rocsparse_spgeam_input_ as rocsparse_spgeam_input;
impl rocsparse_spgeam_output_ {
    /// Select nnz count for output from the SpGEAM descriptor.
    pub const rocsparse_spgeam_output_nnz: rocsparse_spgeam_output_ = rocsparse_spgeam_output_(0);
}
#[repr(transparent)]
/// types_module
/// List of outputs to SpGEAM descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpGEAM descriptor.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spgeam_output_(pub ::core::ffi::c_int);
/// types_module
/// List of outputs to SpGEAM descriptor.
///
/// # Details
///
/// This is a list of possible outputs to the SpGEAM descriptor.
pub use self::rocsparse_spgeam_output_ as rocsparse_spgeam_output;
impl rocsparse_spgeam_alg_ {
    /// Default SpGEAM algorithm for the given format.
    pub const rocsparse_spgeam_alg_default: rocsparse_spgeam_alg_ = rocsparse_spgeam_alg_(0);
}
#[repr(transparent)]
/// types_module
/// List of SpGEAM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spgeam_alg`] types that are used to perform
/// sparse matrix sparse matrix product.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_spgeam_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of SpGEAM algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_spgeam_alg`] types that are used to perform
/// sparse matrix sparse matrix product.
pub use self::rocsparse_spgeam_alg_ as rocsparse_spgeam_alg;
impl rocsparse_gpsv_interleaved_alg_ {
    /// Default gpsv algorithm.
    pub const rocsparse_gpsv_interleaved_alg_default: rocsparse_gpsv_interleaved_alg_ =
        rocsparse_gpsv_interleaved_alg_(0);
    /// QR algorithm.
    pub const rocsparse_gpsv_interleaved_alg_qr: rocsparse_gpsv_interleaved_alg_ =
        rocsparse_gpsv_interleaved_alg_(1);
}
#[repr(transparent)]
/// types_module
/// List of gpsv algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_gpsv_interleaved_alg`] types that are used to solve
/// pentadiagonal linear systems.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocsparse_gpsv_interleaved_alg_(pub ::core::ffi::c_int);
/// types_module
/// List of gpsv algorithms.
///
/// # Details
///
/// This is a list of supported [`rocsparse_gpsv_interleaved_alg`] types that are used to solve
/// pentadiagonal linear systems.
pub use self::rocsparse_gpsv_interleaved_alg_ as rocsparse_gpsv_interleaved_alg;
