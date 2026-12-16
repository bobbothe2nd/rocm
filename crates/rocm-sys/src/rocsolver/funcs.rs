use super::types::*;
use crate::hip::*;
use crate::rocblas::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rocsolver : "rocsolver";
    dev rocsolver_ _exists pastey::paste;

    rocblas_status rocsolver_zlacgv_64(rocblas_handle handle, int64_t n, *mut rocblas_double_complex x, int64_t incx);
    rocblas_status rocsolver_clacgv_64(rocblas_handle handle, int64_t n, *mut rocblas_float_complex x, int64_t incx);
    rocblas_status rocsolver_zlacgv(rocblas_handle handle, rocblas_int n, *mut rocblas_double_complex x, rocblas_int incx);
    rocblas_status rocsolver_clacgv(rocblas_handle handle, rocblas_int n, *mut rocblas_float_complex x, rocblas_int incx);
    rocblas_status rocsolver_zlaswp(rocblas_handle handle, rocblas_int n, *mut rocblas_double_complex A, rocblas_int lda, rocblas_int k1, rocblas_int k2, *const rocblas_int ipiv, rocblas_int incx);
    rocblas_status rocsolver_claswp(rocblas_handle handle, rocblas_int n, *mut rocblas_float_complex A, rocblas_int lda, rocblas_int k1, rocblas_int k2, *const rocblas_int ipiv, rocblas_int incx);
    rocblas_status rocsolver_dlaswp(rocblas_handle handle, rocblas_int n, *mut double A, rocblas_int lda, rocblas_int k1, rocblas_int k2, *const rocblas_int ipiv, rocblas_int incx);
    rocblas_status rocsolver_slaswp(rocblas_handle handle, rocblas_int n, *mut float A, rocblas_int lda, rocblas_int k1, rocblas_int k2, *const rocblas_int ipiv, rocblas_int incx);
}
