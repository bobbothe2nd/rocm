#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ncclComm {
    _unused: [u8; 0],
}
pub type ncclComm_t = *mut ncclComm;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclConfig_t {
    pub size: usize,
    pub magic: ::core::ffi::c_uint,
    pub version: ::core::ffi::c_uint,
    pub blocking: ::core::ffi::c_int,
    pub cgaClusterSize: ::core::ffi::c_int,
    pub minCTAs: ::core::ffi::c_int,
    pub maxCTAs: ::core::ffi::c_int,
    pub netName: *const ::core::ffi::c_char,
    pub splitShare: ::core::ffi::c_int,
    #[cfg(rocm_ver_since = "7.0")]
    pub trafficClass: ::core::ffi::c_int,
    #[cfg(rocm_ver_since = "7.2")]
    pub commName: *const ::core::ffi::c_char,
    #[cfg(rocm_ver_since = "7.2")]
    pub collnetEnable: ::core::ffi::c_int,
    #[cfg(rocm_ver_since = "7.2")]
    pub CTAPolicy: ::core::ffi::c_int,
    #[cfg(rocm_ver_since = "7.2")]
    pub shrinkShare: ::core::ffi::c_int,
    #[cfg(rocm_ver_since = "7.2")]
    pub nvlsCTAs: ::core::ffi::c_int,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclDataType_t {
    ncclInt8 = 0,
    ncclUint8 = 1,
    ncclInt32 = 2,
    ncclUint32 = 3,
    ncclInt64 = 4,
    ncclUint64 = 5,
    ncclFloat16 = 6,
    ncclFloat32 = 7,
    ncclFloat64 = 8,
    ncclBfloat16 = 9,
    ncclFloat8e4m3 = 10,
    ncclFloat8e5m2 = 11,
    ncclNumTypes = 12,
}
impl ncclDataType_t {
    pub const ncclChar: ncclDataType_t = ncclDataType_t::ncclInt8;
}
impl ncclDataType_t {
    pub const ncclDouble: ncclDataType_t = ncclDataType_t::ncclFloat64;
}
impl ncclDataType_t {
    pub const ncclFloat: ncclDataType_t = ncclDataType_t::ncclFloat32;
}
impl ncclDataType_t {
    pub const ncclHalf: ncclDataType_t = ncclDataType_t::ncclFloat16;
}
impl ncclDataType_t {
    pub const ncclInt: ncclDataType_t = ncclDataType_t::ncclInt32;
}
#[cfg(rocm_ver_since = "7.2")]
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct ncclWindow {
    _unused: [u8; 0],
}
#[cfg(rocm_ver_since = "7.2")]
pub type ncclWindow_t = *mut ncclWindow;
pub type ncclSimInfo_t = ncclSimInfo_v22200;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, PartialOrd, PartialEq)]
pub struct ncclSimInfo_v22200 {
    pub size: usize,
    pub magic: ::std::os::raw::c_uint,
    pub version: ::std::os::raw::c_uint,
    pub estimatedTime: f32,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclUniqueId {
    pub internal: [::std::os::raw::c_char; 128usize],
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclRedOp_dummy_t {
    ncclNumOps_dummy = 5,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclRedOp_t {
    ncclSum = 0,
    ncclProd = 1,
    ncclMax = 2,
    ncclMin = 3,
    ncclAvg = 4,
    ncclNumOps = 5,
    ncclMaxRedOp = 2147483647,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclResult_t {
    ncclSuccess = 0,
    ncclUnhandledCudaError = 1,
    ncclSystemError = 2,
    ncclInternalError = 3,
    ncclInvalidArgument = 4,
    ncclInvalidUsage = 5,
    ncclRemoteError = 6,
    ncclInProgress = 7,
    ncclNumResults = 8,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclScalarResidence_t {
    ncclScalarDevice = 0,
    ncclScalarHostImmediate = 1,
}
/// Communicator memory statistic selector
///
/// Identifier passed to [`ncclCommMemStats`](super::ncclCommMemStats) to choose which memory counter to read
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum ncclCommMemStat_t {
    /// Allocated GPU memory that can be suspended (bytes)
    ncclStatGpuMemSuspend = 0,
    /// GPU memory suspended? (0=active, 1=suspended)
    ncclStatGpuMemSuspended = 1,
    /// Allocated GPU memory that cannot be suspended (bytes)
    ncclStatGpuMemPersist = 2,
    /// Total allocated GPU memory tracked by NCCL (bytes)
    ncclStatGpuMemTotal = 3,
}
/// Per-collective configuration. Users assign values to attributes to customize an
/// individual collective call issued through one of the nccl*Config() entry points.
/// Like ncclConfig_t, this is a versioned, append-only struct: in the future, any new
/// members will be added at the end, and existing members will never be removed or
/// reordered. The user owns the storage and must keep the struct (and any linked [`ncclConfigExt_t`])
/// valid for the duration of every call that uses it. The same configuration must be
/// set on every rank; NCCL validates it only locally.
pub type ncclCollConfig_t = ncclCollConfig_v23200;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclCollConfig_v23200 {
    // attributes that users should never touch.
    pub size: usize,
    pub magic: ::core::ffi::c_uint,
    pub version: ::core::ffi::c_uint,
    /// non-circular linked list of vendor-specific extension options, or NULL.
    pub ext: *mut ncclConfigExt_t,
    /* resource tuning (NCCL_CONFIG_UNDEF_INT == unset; NCCL picks). */
    /// lower bound on channels/CTAs
    pub minCTAs: ::core::ffi::c_int,
    /// Upper bound on channels/CTAs, must be <= comm->maxCTAs
    pub maxCTAs: ::core::ffi::c_int,
    /// NVLS-pool-specific channel cap
    pub nvlsCTAs: ::core::ffi::c_int,
    /// CUDA thread-block-cluster size (Hopper+), should be the same for all
    /// collectives in the same Group. Inconsistent `cgaClusterSize` in a Group
    /// is undefined behavior.
    pub cgaClusterSize: ::core::ffi::c_int,
    /* algorithm selection: filter which algorithm(s) this call may use. */
    /// selection string; NULL/UNDEF/"" == automatic
    pub algSelection: *const ::core::ffi::c_char,
    /// default 1 (true): unsatisfiable selection is an erro
    pub forceAlgSelection: ::core::ffi::c_int,
    /// NCCL_CTA_POLICY_* bitmask; UNDEF == inherit comm-level CTAPolicy
    pub CTAPolicy: ::core::ffi::c_int,
    /// user-provided profiler tag: an opaque value delivered verbatim to profiler plugins with this
    /// call's profiler events. Default to 0 as untagged. It does not affect execution. NCCL reserves
    /// profiler-tag values with the most-significant bit set (>= 0x8000000000000000) for possible future
    /// predefined tags; applications should use values with the MSB clear. */
    pub userProfilerTag: u64,
    /// Caller-owned, rank-local CUDA event recorded at collective kernel launch completion.
    ///
    /// Create it with hipEventDisableTiming; interprocess and interop events are unsupported.
    /// Every rank must provide a non-NULL event or every rank must provide NULL. Keep the event
    /// alive through all queued waits and captured-graph executions. At most one non-NULL event
    /// per communicator is supported in a group. CUDA < 12.3 records it before launch. */
    pub launchCompletionEvent: crate::hip::hipEvent_t,
}
pub use ncclConfigExt as ncclConfigExt_t;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclConfigExt {
    /// next option in the list, or NULL to terminate
    pub next: *mut Self,
    pub key: ncclConfigExt_key,
    pub val: ncclConfigExt_val,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclConfigExt_key {
    /// vendor choose their own unique value as vendorId
    pub vendorId: ::core::ffi::c_int,
    /// vendor-defined id distinguishing options within a vendor
    pub optionId: ::core::ffi::c_int,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
pub union ncclConfigExt_val {
    /// integer value
    pub i: ::core::ffi::c_int,
    /// C-style string value
    pub s: *const ::core::ffi::c_char,
    /// opaque pointer-sized value
    pub raw: *mut ::core::ffi::c_void,
}
/// Wait Signal Descriptor
///
/// Describes how many signal operations to wait for from a particular rank
/// on a given signal index and context.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclWaitSignalDesc_t {
    /// Number of signal operations to wait for
    pub opCnt: ::core::ffi::c_int,
    /// Target peer to wait for signals from
    pub peer: ::core::ffi::c_int,
    /// Signal index identifier
    pub sigIdx: ::core::ffi::c_int,
    /// Context identifier
    pub ctx: ::core::ffi::c_int,
}
pub type mscclAlgoHandle_t = ::core::ffi::c_int;
pub type ncclEncryptionConfig_t = ncclEncryptionConfig_v23200;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclEncryptionConfig_v23200 {
    /* attributes that users should never touch. */
    pub size: usize,
    pub magic: ::core::ffi::c_uint,
    pub version: ::core::ffi::c_uint,
    /* attributes that users are able to customize. */
    pub mode: ::core::ffi::c_int,
    pub psk: *const ::core::ffi::c_char,
}
pub type ncclParamHandle_t = *mut ncclParamHandle;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ncclParamHandle {
    _unused: [u8; 0],
}
