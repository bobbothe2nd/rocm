/// Represents a discrete probability distribution
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct rocrand_discrete_distribution_st {
    /// Number of entries in the probability table
    pub size: ::core::ffi::c_uint,
    /// The distribution can be offset
    pub offset: ::core::ffi::c_uint,
    /// Alias table
    pub alias: *mut ::core::ffi::c_uint,
    ///Probability data for the alias table
    pub probability: *mut f64,
    /// Cumulative distribution function
    pub cdf: *mut f64,
}
pub type rocrand_discrete_distribution = *mut rocrand_discrete_distribution_st;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct rocrand_generator_base_type {
    _unused: [u8; 0],
}
/// ROCRAND_DOCS_TYPEDEFS
///
/// rocRAND random number generator (opaque)
pub type rocrand_generator = *mut rocrand_generator_base_type;
impl rocrand_status {
    /// No errors
    pub const ROCRAND_STATUS_SUCCESS: rocrand_status = rocrand_status(0);
    /// Header file and linked library version do not match
    pub const ROCRAND_STATUS_VERSION_MISMATCH: rocrand_status = rocrand_status(100);
    /// Generator was not created using rocrand_create_generator
    pub const ROCRAND_STATUS_NOT_CREATED: rocrand_status = rocrand_status(101);
    /// Memory allocation failed during execution
    pub const ROCRAND_STATUS_ALLOCATION_FAILED: rocrand_status = rocrand_status(102);
    /// Generator type is wrong
    pub const ROCRAND_STATUS_TYPE_ERROR: rocrand_status = rocrand_status(103);
    /// Argument out of range
    pub const ROCRAND_STATUS_OUT_OF_RANGE: rocrand_status = rocrand_status(104);
    pub const ROCRAND_STATUS_LENGTH_NOT_MULTIPLE: rocrand_status = rocrand_status(105);
    /// GPU does not have double precision
    pub const ROCRAND_STATUS_DOUBLE_PRECISION_REQUIRED: rocrand_status = rocrand_status(106);
    /// Kernel launch failure
    pub const ROCRAND_STATUS_LAUNCH_FAILURE: rocrand_status = rocrand_status(107);
    /// Internal library error
    pub const ROCRAND_STATUS_INTERNAL_ERROR: rocrand_status = rocrand_status(108);
}
#[repr(transparent)]
/// rocRAND function call status type
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocrand_status(pub ::core::ffi::c_int);
impl rocrand_rng_type {
    /// Default pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_DEFAULT: rocrand_rng_type = rocrand_rng_type(400);
    /// XORWOW pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_XORWOW: rocrand_rng_type = rocrand_rng_type(401);
    /// MRG32k3a pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_MRG32K3A: rocrand_rng_type = rocrand_rng_type(402);
    /// Mersenne Twister MTGP32 pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_MTGP32: rocrand_rng_type = rocrand_rng_type(403);
    /// PHILOX-4x32-10 pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_PHILOX4_32_10: rocrand_rng_type = rocrand_rng_type(404);
    /// MRG31k3p pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_MRG31K3P: rocrand_rng_type = rocrand_rng_type(405);
    /// LFSR113 pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_LFSR113: rocrand_rng_type = rocrand_rng_type(406);
    /// Mersenne Twister MT19937 pseudorandom generator
    pub const ROCRAND_RNG_PSEUDO_MT19937: rocrand_rng_type = rocrand_rng_type(407);
    pub const ROCRAND_RNG_PSEUDO_THREEFRY2_32_20: rocrand_rng_type = rocrand_rng_type(408);
    pub const ROCRAND_RNG_PSEUDO_THREEFRY2_64_20: rocrand_rng_type = rocrand_rng_type(409);
    pub const ROCRAND_RNG_PSEUDO_THREEFRY4_32_20: rocrand_rng_type = rocrand_rng_type(410);
    pub const ROCRAND_RNG_PSEUDO_THREEFRY4_64_20: rocrand_rng_type = rocrand_rng_type(411);
    /// Default quasirandom generator
    pub const ROCRAND_RNG_QUASI_DEFAULT: rocrand_rng_type = rocrand_rng_type(500);
    /// Sobol32 quasirandom generator
    pub const ROCRAND_RNG_QUASI_SOBOL32: rocrand_rng_type = rocrand_rng_type(501);
    /// Scrambled Sobol32 quasirandom generator
    pub const ROCRAND_RNG_QUASI_SCRAMBLED_SOBOL32: rocrand_rng_type = rocrand_rng_type(502);
    /// Sobol64 quasirandom generator
    pub const ROCRAND_RNG_QUASI_SOBOL64: rocrand_rng_type = rocrand_rng_type(504);
    /// Scrambled Sobol64 quasirandom generator
    pub const ROCRAND_RNG_QUASI_SCRAMBLED_SOBOL64: rocrand_rng_type = rocrand_rng_type(505);
}
#[repr(transparent)]
/// rocRAND generator type
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocrand_rng_type(pub ::core::ffi::c_int);
impl rocrand_ordering {
    /// Best ordering for pseudorandom results
    pub const ROCRAND_ORDERING_PSEUDO_BEST: rocrand_ordering = rocrand_ordering(100);
    /// Default ordering for pseudorandom results
    pub const ROCRAND_ORDERING_PSEUDO_DEFAULT: rocrand_ordering = rocrand_ordering(101);
    /// Fast lower quality pseudorandom results
    pub const ROCRAND_ORDERING_PSEUDO_SEEDED: rocrand_ordering = rocrand_ordering(102);
    /// Legacy ordering for pseudorandom results
    pub const ROCRAND_ORDERING_PSEUDO_LEGACY: rocrand_ordering = rocrand_ordering(103);
    pub const ROCRAND_ORDERING_PSEUDO_DYNAMIC: rocrand_ordering = rocrand_ordering(104);
    /// n-dimensional ordering for quasirandom results
    pub const ROCRAND_ORDERING_QUASI_DEFAULT: rocrand_ordering = rocrand_ordering(201);
}
#[repr(transparent)]
/// rocRAND generator ordering
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocrand_ordering(pub ::core::ffi::c_int);
impl rocrand_direction_vector_set {
    pub const ROCRAND_DIRECTION_VECTORS_32_JOEKUO6: rocrand_direction_vector_set =
        rocrand_direction_vector_set(101);
    pub const ROCRAND_SCRAMBLED_DIRECTION_VECTORS_32_JOEKUO6: rocrand_direction_vector_set =
        rocrand_direction_vector_set(102);
    pub const ROCRAND_DIRECTION_VECTORS_64_JOEKUO6: rocrand_direction_vector_set =
        rocrand_direction_vector_set(103);
    pub const ROCRAND_SCRAMBLED_DIRECTION_VECTORS_64_JOEKUO6: rocrand_direction_vector_set =
        rocrand_direction_vector_set(104);
}
#[repr(transparent)]
/// rocRAND vector set
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct rocrand_direction_vector_set(pub ::core::ffi::c_int);
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Hash, PartialOrd, Ord, PartialEq, Eq, Copy, Clone)]
pub struct __half {
    pub __x: u16,
}
pub use __half as half;
