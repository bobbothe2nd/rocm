use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hiptensor : "hiptensor";
    dev hiptensor_ _exists pastey::paste;

    hiptensorStatus_t hiptensorCreate(*mut hiptensorHandle_t handle);
    hiptensorStatus_t hiptensorDestroy(hiptensorHandle_t handle);
    hiptensorStatus_t hiptensorHandleResizePlanCache(hiptensorHandle_t handle, uint32_t numEntries);
    hiptensorStatus_t hiptensorHandleWritePlanCacheToFile(hiptensorHandle_t handle, *const char fileName);
    hiptensorStatus_t hiptensorHandleReadPlanCacheFromFile(hiptensorHandle_t handle, *const char fileName, *mut uint32_t numCachelinesRead);
    hiptensorStatus_t hiptensorWriteKernelCacheToFile(hiptensorHandle_t handle, *const char fileName);
    hiptensorStatus_t hiptensorReadKernelCacheFromFile(hiptensorHandle_t handle, *const char fileName);
    hiptensorStatus_t hiptensorCreateTensorDescriptor(hiptensorHandle_t handle, *mut hiptensorTensorDescriptor_t desc, *const uint32_t numModes, *const int64_t lens, *const int64_t strides, hiptensorDataType_t dataType, uint32_t alignmentRequirement);
    hiptensorStatus_t hiptensorDestroyTensorDescriptor(hiptensorTensorDescriptor_t desc);
    hiptensorStatus_t hiptensorDestroyOperationDescriptor(hiptensorOperationDescriptor_t desc);
    hiptensorStatus_t hiptensorOperationDescriptorSetAttribute(hiptensorHandle_t handle, hiptensorOperationDescriptor_t desc, hiptensorOperationDescriptorAttribute_t attr, *const void buf, size_t sizeInBytes);
    hiptensorStatus_t hiptensorOperationDescriptorGetAttribute(hiptensorHandle_t handle, hiptensorOperationDescriptor_t desc, hiptensorOperationDescriptorAttribute_t attr, *mut void buf, size_t sizeInBytes);
    hiptensorStatus_t hiptensorCreatePlanPreference(hiptensorHandle_t handle, *mut hiptensorPlanPreference_t pref, hiptensorAlgo_t algo, hiptensorJitMode_t jitMode);
    hiptensorStatus_t hiptensorDestroyPlanPreference(hiptensorPlanPreference_t pref);
    hiptensorStatus_t hiptensorPlanPreferenceSetAttribute(hiptensorHandle_t handle, hiptensorPlanPreference_t pref, hiptensorPlanPreferenceAttribute_t attr, *const void buf, size_t sizeInBytes);
    hiptensorStatus_t hiptensorPlanGetAttribute(hiptensorHandle_t handle, hiptensorPlan_t plan, hiptensorPlanAttribute_t attr, *mut void buf, size_t sizeInBytes);
    hiptensorStatus_t hiptensorEstimateWorkspaceSize(hiptensorHandle_t handle, hiptensorOperationDescriptor_t desc, hiptensorPlanPreference_t planPref, hiptensorWorksizePreference_t workspacePref, *mut uint64_t workspaceSizeEstimate);
    hiptensorStatus_t hiptensorCreatePlan(hiptensorHandle_t handle, *mut hiptensorPlan_t plan, hiptensorOperationDescriptor_t desc, hiptensorPlanPreference_t pref, uint64_t workspaceSizeLimit);
    hiptensorStatus_t hiptensorDestroyPlan(hiptensorPlan_t plan);
    *const char hiptensorGetErrorString(hiptensorStatus_t error);
    size_t hiptensorGetVersion();
    int hiptensorGetHiprtVersion();
    hiptensorStatus_t hiptensorCreateContraction(hiptensorHandle_t handle, *mut hiptensorOperationDescriptor_t desc, hiptensorTensorDescriptor_t descA, *const int32_t modeA, hiptensorOperator_t opA, hiptensorTensorDescriptor_t descB, *mut int32_t modeB, hiptensorOperator_t opB, hiptensorTensorDescriptor_t descC, *mut int32_t modeC, hiptensorOperator_t opC, hiptensorTensorDescriptor_t descD, *mut int32_t modeD, hiptensorComputeDescriptor_t descCompute);
    hiptensorStatus_t hiptensorContract(hiptensorHandle_t handle, hiptensorPlan_t plan, *const void alpha, *const void A, *const void B, *const void beta, *const void C, *mut void D, *mut void workspace, uint64_t workspaceSize, hipStream_t stream);
    hiptensorStatus_t hiptensorCreateContractionTrinary(hiptensorHandle_t handle, *mut hiptensorOperationDescriptor_t desc, hiptensorTensorDescriptor_t descA, *const int32_t modeA, hiptensorOperator_t opA, hiptensorTensorDescriptor_t descB, *const int32_t modeB, hiptensorOperator_t opB, hiptensorTensorDescriptor_t descC, *const int32_t modeC, hiptensorOperator_t opC, hiptensorTensorDescriptor_t descD, *const int32_t modeD, hiptensorOperator_t opD, hiptensorTensorDescriptor_t descE, *mut int32_t modeE, hiptensorComputeDescriptor_t descCompute);
    hiptensorStatus_t hiptensorContractTrinary(hiptensorHandle_t handle, hiptensorPlan_t plan, *const void alpha, *const void A, *const void B, *const void C, *const void beta, *const void D, *mut void E, *mut void workspace, uint64_t workspaceSize, hipStream_t stream);
    hiptensorStatus_t hiptensorCreatePermutation(hiptensorHandle_t handle, *mut hiptensorOperationDescriptor_t desc, hiptensorTensorDescriptor_t descA, *const int32_t modeA, hiptensorOperator_t opA, hiptensorTensorDescriptor_t descB, *const int32_t modeB, hiptensorComputeDescriptor_t descCompute);
    hiptensorStatus_t hiptensorPermute(hiptensorHandle_t handle, hiptensorPlan_t plan, *const void alpha, *const void A, *mut void B, hipStream_t stream);
    hiptensorStatus_t hiptensorCreateElementwiseBinary(hiptensorHandle_t handle, *mut hiptensorOperationDescriptor_t desc, hiptensorTensorDescriptor_t descA, *const int32_t modeA, hiptensorOperator_t opA, hiptensorTensorDescriptor_t descC, *const int32_t modeC, hiptensorOperator_t opC, hiptensorTensorDescriptor_t descD, *const int32_t modeD, hiptensorOperator_t opAC, hiptensorComputeDescriptor_t descCompute);
    hiptensorStatus_t hiptensorElementwiseBinaryExecute(hiptensorHandle_t handle, hiptensorPlan_t plan, *const void alpha, *const void A, *const void gamma, *const void C, *mut void D, hipStream_t stream);
    hiptensorStatus_t hiptensorCreateElementwiseTrinary(hiptensorHandle_t handle, *mut hiptensorOperationDescriptor_t desc, hiptensorTensorDescriptor_t descA, *const int32_t modeA, hiptensorOperator_t opA, hiptensorTensorDescriptor_t descB, *const int32_t modeB, hiptensorOperator_t opB, hiptensorTensorDescriptor_t descC, *const int32_t modeC, hiptensorOperator_t opC, hiptensorTensorDescriptor_t descD, *const int32_t modeD, hiptensorOperator_t opAB, hiptensorOperator_t opABC, hiptensorComputeDescriptor_t descCompute);
    hiptensorStatus_t hiptensorElementwiseTrinaryExecute(hiptensorHandle_t handle, hiptensorPlan_t plan, *const void alpha, *const void A, *const void beta, *const void B, *const void gamma, *const void C, *mut void D, hipStream_t stream);
    hiptensorStatus_t hiptensorCreateReduction(hiptensorHandle_t handle, *mut hiptensorOperationDescriptor_t desc, hiptensorTensorDescriptor_t descA, *const int32_t modeA, hiptensorOperator_t opA, hiptensorTensorDescriptor_t descC, *const int32_t modeC, hiptensorOperator_t opC, hiptensorTensorDescriptor_t descD, *const int32_t modeD, hiptensorOperator_t opReduce, hiptensorComputeDescriptor_t descCompute);
    hiptensorStatus_t hiptensorReduce(hiptensorHandle_t handle, hiptensorPlan_t plan, *const void alpha, *const void A, *const void beta, *const void C, *mut void D, *mut void workspace, uint64_t workspaceSize, hipStream_t stream);
    hiptensorStatus_t hiptensorLoggerSetCallback(hiptensorLoggerCallback_t callback);
    hiptensorStatus_t hiptensorLoggerSetFile(*mut FILE file);
    hiptensorStatus_t hiptensorLoggerOpenFile(*const char logFile);
    hiptensorStatus_t hiptensorLoggerSetLevel(hiptensorLogLevel_t level);
    hiptensorStatus_t hiptensorLoggerSetMask(int32_t mask);
    hiptensorStatus_t hiptensorLoggerForceDisable();
}
