use rocm_include::ctype::*;

pub type roctx_range_id_t = u64;

rocm_include::link! {
    roctx64 : "roctx" : rocm_ver;
    dev roctx_ _exists pastey::paste;

    rvoid roctxMarkA(*const char message);
    int roctxRangePop();
    int roctxRangePushA(*const char message);
    roctx_range_id_t roctxRangeStartA(*const char message);
    rvoid roctxRangeStop(roctx_range_id_t id);
    uint32_t roctx_version_major();
    uint32_t roctx_version_minor();
}
