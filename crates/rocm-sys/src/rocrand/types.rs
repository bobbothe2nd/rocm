#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct rocrand_discrete_distribution_st {
    pub size: ::std::os::raw::c_uint,
    pub offset: ::std::os::raw::c_uint,
    pub alias: *mut ::std::os::raw::c_uint,
    pub probability: *mut f64,
    pub cdf: *mut f64,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct rocrand_generator_base_type {
    _unused: [u8; 0],
}
