pub type hiprandGenerator_st = crate::rocrand::rocrand_generator_base_type;
/// Represents a discrete probability distribution
pub type hiprandDiscreteDistribution_st = crate::rocrand::rocrand_discrete_distribution_st;
/// Convenience typedef for Sobol 32 direction vector array
pub type hiprandDirectionVectors32_t = [::core::ffi::c_uint; 32usize];
/// Convenience typedef for Sobol 64 direction vector array
pub type hiprandDirectionVectors64_t = [::core::ffi::c_ulonglong; 64usize];
/// HIPRAND_DOCS_TYPEDEFS
///
/// hipRAND random number generator (opaque)
pub type hiprandGenerator_t = *mut hiprandGenerator_st;
/// HIPRAND_DOCS_TYPEDEFS
///
/// hipRAND discrete distribution
pub type hiprandDiscreteDistribution_t = *mut hiprandDiscreteDistribution_st;
impl hiprandStatus {
    /// Success
    pub const HIPRAND_STATUS_SUCCESS: hiprandStatus = hiprandStatus(0);
    /// Header file and linked library version do not match
    pub const HIPRAND_STATUS_VERSION_MISMATCH: hiprandStatus = hiprandStatus(100);
    /// Generator not created
    pub const HIPRAND_STATUS_NOT_INITIALIZED: hiprandStatus = hiprandStatus(101);
    /// Memory allocation failed
    pub const HIPRAND_STATUS_ALLOCATION_FAILED: hiprandStatus = hiprandStatus(102);
    /// Generator type is wrong
    pub const HIPRAND_STATUS_TYPE_ERROR: hiprandStatus = hiprandStatus(103);
    /// Argument out of range
    pub const HIPRAND_STATUS_OUT_OF_RANGE: hiprandStatus = hiprandStatus(104);
    pub const HIPRAND_STATUS_LENGTH_NOT_MULTIPLE: hiprandStatus = hiprandStatus(105);
    /// GPU does not have double precision
    pub const HIPRAND_STATUS_DOUBLE_PRECISION_REQUIRED: hiprandStatus = hiprandStatus(106);
    /// Kernel launch failure
    pub const HIPRAND_STATUS_LAUNCH_FAILURE: hiprandStatus = hiprandStatus(201);
    /// Preexisting failure on library entry
    pub const HIPRAND_STATUS_PREEXISTING_FAILURE: hiprandStatus = hiprandStatus(202);
    /// Initialization of HIP failed
    pub const HIPRAND_STATUS_INITIALIZATION_FAILED: hiprandStatus = hiprandStatus(203);
    pub const HIPRAND_STATUS_ARCH_MISMATCH: hiprandStatus = hiprandStatus(204);
    /// Internal library error
    pub const HIPRAND_STATUS_INTERNAL_ERROR: hiprandStatus = hiprandStatus(999);
    /// Feature not implemented yet
    pub const HIPRAND_STATUS_NOT_IMPLEMENTED: hiprandStatus = hiprandStatus(1000);
}
#[repr(transparent)]
/// hipRAND function call status type
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hiprandStatus(pub ::core::ffi::c_int);
/// hipRAND function call status type
pub use self::hiprandStatus as hiprandStatus_t;
impl hiprandRngType {
    /// \\cond
    pub const HIPRAND_RNG_TEST: hiprandRngType = hiprandRngType(0);
    /// Default pseudorandom generator
    pub const HIPRAND_RNG_PSEUDO_DEFAULT: hiprandRngType = hiprandRngType(400);
    /// XORWOW pseudorandom generator
    pub const HIPRAND_RNG_PSEUDO_XORWOW: hiprandRngType = hiprandRngType(401);
    /// MRG32k3a pseudorandom generator
    pub const HIPRAND_RNG_PSEUDO_MRG32K3A: hiprandRngType = hiprandRngType(402);
    /// Mersenne Twister MTGP32 pseudorandom generator
    pub const HIPRAND_RNG_PSEUDO_MTGP32: hiprandRngType = hiprandRngType(403);
    /// Mersenne Twister 19937
    pub const HIPRAND_RNG_PSEUDO_MT19937: hiprandRngType = hiprandRngType(404);
    /// PHILOX_4x32 (10 rounds) pseudorandom generator
    pub const HIPRAND_RNG_PSEUDO_PHILOX4_32_10: hiprandRngType = hiprandRngType(405);
    /// Default quasirandom generator
    pub const HIPRAND_RNG_QUASI_DEFAULT: hiprandRngType = hiprandRngType(500);
    /// Sobol32 quasirandom generator
    pub const HIPRAND_RNG_QUASI_SOBOL32: hiprandRngType = hiprandRngType(501);
    /// Scrambled Sobol32 quasirandom generator
    pub const HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL32: hiprandRngType = hiprandRngType(502);
    /// Sobol64 quasirandom generator
    pub const HIPRAND_RNG_QUASI_SOBOL64: hiprandRngType = hiprandRngType(503);
    /// Scrambled Sobol64 quasirandom generator
    pub const HIPRAND_RNG_QUASI_SCRAMBLED_SOBOL64: hiprandRngType = hiprandRngType(504);
}
#[repr(transparent)]
/// hipRAND generator type
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hiprandRngType(pub ::core::ffi::c_int);
/// hipRAND generator type
pub use self::hiprandRngType as hiprandRngType_t;
impl hiprandOrdering {
    /// Best ordering for pseudorandom results
    pub const HIPRAND_ORDERING_PSEUDO_BEST: hiprandOrdering = hiprandOrdering(100);
    pub const HIPRAND_ORDERING_PSEUDO_DEFAULT: hiprandOrdering = hiprandOrdering(101);
    pub const HIPRAND_ORDERING_PSEUDO_SEEDED: hiprandOrdering = hiprandOrdering(102);
    pub const HIPRAND_ORDERING_PSEUDO_LEGACY: hiprandOrdering = hiprandOrdering(103);
    pub const HIPRAND_ORDERING_PSEUDO_DYNAMIC: hiprandOrdering = hiprandOrdering(104);
    pub const HIPRAND_ORDERING_QUASI_DEFAULT: hiprandOrdering = hiprandOrdering(201);
}
#[repr(transparent)]
/// hipRAND generator ordering
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hiprandOrdering(pub ::core::ffi::c_int);
/// hipRAND generator ordering
pub use self::hiprandOrdering as hiprandOrdering_t;
impl hiprandDirectionVectorSet {
    pub const HIPRAND_DIRECTION_VECTORS_32_JOEKUO6: hiprandDirectionVectorSet =
        hiprandDirectionVectorSet(101);
    pub const HIPRAND_SCRAMBLED_DIRECTION_VECTORS_32_JOEKUO6: hiprandDirectionVectorSet =
        hiprandDirectionVectorSet(102);
    pub const HIPRAND_DIRECTION_VECTORS_64_JOEKUO6: hiprandDirectionVectorSet =
        hiprandDirectionVectorSet(103);
    pub const HIPRAND_SCRAMBLED_DIRECTION_VECTORS_64_JOEKUO6: hiprandDirectionVectorSet =
        hiprandDirectionVectorSet(104);
}
#[repr(transparent)]
/// hipRAND vector set for quasirandom generators.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hiprandDirectionVectorSet(pub ::core::ffi::c_int);
/// hipRAND vector set for quasirandom generators.
pub use self::hiprandDirectionVectorSet as hiprandDirectionVectorSet_t;
#[repr(C)]
#[derive(Debug, Hash, PartialOrd, Ord, PartialEq, Eq, Copy, Clone)]
pub struct __half {
    pub __x: u16,
}
pub use __half as half;
