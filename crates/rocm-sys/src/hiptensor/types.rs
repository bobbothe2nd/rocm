#[repr(i32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorAlgo_t {
    HIPTENSOR_ALGO_ACTOR_CRITIC = -8,
    HIPTENSOR_ALGO_DEFAULT = -1,
    HIPTENSOR_ALGO_DEFAULT_PATIENT = -6,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorAutotuneMode_t {
    HIPTENSOR_AUTOTUNE_MODE_NONE = 0,
    HIPTENSOR_AUTOTUNE_MODE_INCREMENTAL = 1,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorCacheMode_t {
    HIPTENSOR_CACHE_MODE_NONE = 0,
    HIPTENSOR_CACHE_MODE_PEDANTIC = 1,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorComputeDescriptor_t {
    HIPTENSOR_COMPUTE_DESC_32F = 4,
    HIPTENSOR_COMPUTE_DESC_64F = 16,
    HIPTENSOR_COMPUTE_DESC_16F = 1,
    HIPTENSOR_COMPUTE_DESC_16BF = 1024,
    HIPTENSOR_COMPUTE_DESC_C32F = 2048,
    HIPTENSOR_COMPUTE_DESC_C64F = 4096,
    HIPTENSOR_COMPUTE_DESC_NONE = 0,
    HIPTENSOR_COMPUTE_DESC_8U = 64,
    HIPTENSOR_COMPUTE_DESC_8I = 256,
    HIPTENSOR_COMPUTE_DESC_32U = 128,
    HIPTENSOR_COMPUTE_DESC_32I = 512,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorDataType_t {
    HIPTENSOR_R_32F = 0,
    HIPTENSOR_R_64F = 1,
    HIPTENSOR_R_16F = 2,
    HIPTENSOR_R_8I = 3,
    HIPTENSOR_C_32F = 4,
    HIPTENSOR_C_64F = 5,
    HIPTENSOR_C_16F = 6,
    HIPTENSOR_C_8I = 7,
    HIPTENSOR_R_8U = 8,
    HIPTENSOR_C_8U = 9,
    HIPTENSOR_R_32I = 10,
    HIPTENSOR_C_32I = 11,
    HIPTENSOR_R_32U = 12,
    HIPTENSOR_C_32U = 13,
    HIPTENSOR_R_16BF = 14,
    HIPTENSOR_C_16BF = 15,
    HIPTENSOR_R_4I = 16,
    HIPTENSOR_C_4I = 17,
    HIPTENSOR_R_4U = 18,
    HIPTENSOR_C_4U = 19,
    HIPTENSOR_R_16I = 20,
    HIPTENSOR_C_16I = 21,
    HIPTENSOR_R_16U = 22,
    HIPTENSOR_C_16U = 23,
    HIPTENSOR_R_64I = 24,
    HIPTENSOR_C_64I = 25,
    HIPTENSOR_R_64U = 26,
    HIPTENSOR_C_64U = 27,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hiptensorHandle {
    _unused: [u8; 0],
}
pub type hiptensorHandle_t = *mut hiptensorHandle;
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorJitMode_t {
    HIPTENSOR_JIT_MODE_NONE = 0,
    HIPTENSOR_JIT_MODE_DEFAULT = 1,
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorLogLevel_t {
    HIPTENSOR_LOG_LEVEL_OFF = 0,
    HIPTENSOR_LOG_LEVEL_ERROR = 1,
    HIPTENSOR_LOG_LEVEL_PERF_TRACE = 2,
    HIPTENSOR_LOG_LEVEL_PERF_HINT = 4,
    HIPTENSOR_LOG_LEVEL_HEURISTICS_TRACE = 8,
    HIPTENSOR_LOG_LEVEL_API_TRACE = 16,
}
pub type hiptensorLoggerCallback_t = ::std::option::Option<
    unsafe extern "C" fn(
        logContext: i32,
        funcName: *const ::std::os::raw::c_char,
        msg: *const ::std::os::raw::c_char,
    ),
>;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hiptensorOperationDescriptor {
    _unused: [u8; 0],
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorOperationDescriptorAttribute_t {
    HIPTENSOR_OPERATION_DESCRIPTOR_TAG = 0,
    HIPTENSOR_OPERATION_DESCRIPTOR_SCALAR_TYPE = 1,
    HIPTENSOR_OPERATION_DESCRIPTOR_FLOPS = 2,
    HIPTENSOR_OPERATION_DESCRIPTOR_MOVED_BYTES = 3,
    HIPTENSOR_OPERATION_DESCRIPTOR_PADDING_LEFT = 4,
    HIPTENSOR_OPERATION_DESCRIPTOR_PADDING_RIGHT = 5,
    HIPTENSOR_OPERATION_DESCRIPTOR_PADDING_VALUE = 6,
}
pub type hiptensorOperationDescriptor_t = *mut hiptensorOperationDescriptor;
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorOperator_t {
    HIPTENSOR_OP_IDENTITY = 1,
    HIPTENSOR_OP_SQRT = 2,
    HIPTENSOR_OP_RELU = 8,
    HIPTENSOR_OP_CONJ = 9,
    HIPTENSOR_OP_RCP = 10,
    HIPTENSOR_OP_SIGMOID = 11,
    HIPTENSOR_OP_TANH = 12,
    HIPTENSOR_OP_EXP = 22,
    HIPTENSOR_OP_LOG = 23,
    HIPTENSOR_OP_ABS = 24,
    HIPTENSOR_OP_NEG = 25,
    HIPTENSOR_OP_SIN = 26,
    HIPTENSOR_OP_COS = 27,
    HIPTENSOR_OP_TAN = 28,
    HIPTENSOR_OP_SINH = 29,
    HIPTENSOR_OP_COSH = 30,
    HIPTENSOR_OP_ASIN = 31,
    HIPTENSOR_OP_ACOS = 32,
    HIPTENSOR_OP_ATAN = 33,
    HIPTENSOR_OP_ASINH = 34,
    HIPTENSOR_OP_ACOSH = 35,
    HIPTENSOR_OP_ATANH = 36,
    HIPTENSOR_OP_CEIL = 37,
    HIPTENSOR_OP_FLOOR = 38,
    HIPTENSOR_OP_ADD = 3,
    HIPTENSOR_OP_MUL = 5,
    HIPTENSOR_OP_MAX = 6,
    HIPTENSOR_OP_MIN = 7,
    HIPTENSOR_OP_UNKNOWN = 126,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hiptensorPlan {
    _unused: [u8; 0],
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorPlanAttribute_t {
    HIPTENSOR_PLAN_REQUIRED_WORKSPACE = 0,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hiptensorPlanPreference {
    _unused: [u8; 0],
}
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorPlanPreferenceAttribute_t {
    HIPTENSOR_PLAN_PREFERENCE_AUTOTUNE_MODE = 0,
    HIPTENSOR_PLAN_PREFERENCE_CACHE_MODE = 1,
    HIPTENSOR_PLAN_PREFERENCE_INCREMENTAL_COUNT = 2,
    HIPTENSOR_PLAN_PREFERENCE_ALGO = 3,
    HIPTENSOR_PLAN_PREFERENCE_KERNEL_RANK = 4,
    HIPTENSOR_PLAN_PREFERENCE_JIT = 5,
}
pub type hiptensorPlanPreference_t = *mut hiptensorPlanPreference;
pub type hiptensorPlan_t = *mut hiptensorPlan;
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorStatus_t {
    HIPTENSOR_STATUS_SUCCESS = 0,
    HIPTENSOR_STATUS_NOT_INITIALIZED = 1,
    HIPTENSOR_STATUS_ALLOC_FAILED = 3,
    HIPTENSOR_STATUS_INVALID_VALUE = 7,
    HIPTENSOR_STATUS_ARCH_MISMATCH = 8,
    HIPTENSOR_STATUS_EXECUTION_FAILED = 13,
    HIPTENSOR_STATUS_INTERNAL_ERROR = 14,
    HIPTENSOR_STATUS_NOT_SUPPORTED = 15,
    HIPTENSOR_STATUS_CK_ERROR = 17,
    HIPTENSOR_STATUS_HIP_ERROR = 18,
    HIPTENSOR_STATUS_INSUFFICIENT_WORKSPACE = 19,
    HIPTENSOR_STATUS_INSUFFICIENT_DRIVER = 20,
    HIPTENSOR_STATUS_IO_ERROR = 21,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct hiptensorTensorDescriptor {
    _unused: [u8; 0],
}
pub type hiptensorTensorDescriptor_t = *mut hiptensorTensorDescriptor;
#[repr(u32)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub enum hiptensorWorksizePreference_t {
    HIPTENSOR_WORKSPACE_MIN = 1,
    HIPTENSOR_WORKSPACE_DEFAULT = 2,
    HIPTENSOR_WORKSPACE_MAX = 3,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug)]
pub struct FILE {
    _unused: [u8; 0],
}
