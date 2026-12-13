use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rccl : "rccl";
    dev rccl_ _exists pastey::paste;

    ncclResult_t ncclMemAlloc(*mut *mut void ptr, size_t size);
    ncclResult_t pncclMemAlloc(*mut *mut void ptr, size_t size);
    ncclResult_t ncclMemFree(*mut void ptr);
    ncclResult_t pncclMemFree(*mut void ptr);
    ncclResult_t ncclGetVersion(*mut int version);
    ncclResult_t ncclGetUniqueId(*mut ncclUniqueId uniqueId);
    ncclResult_t ncclCommInitRankConfig(*mut ncclComm_t comm, int nranks, ncclUniqueId commId, int rank, *mut ncclConfig_t config);
    ncclResult_t ncclCommInitRank(*mut ncclComm_t comm, int nranks, ncclUniqueId commId, int rank);
    ncclResult_t ncclCommInitAll(*mut ncclComm_t comm, int ndev, *const int devlist);
    ncclResult_t ncclCommFinalize(ncclComm_t comm);
    ncclResult_t ncclCommDestroy(ncclComm_t comm);
    ncclResult_t ncclCommAbort(ncclComm_t comm);
    ncclResult_t ncclCommRevoke(ncclComm_t comm, int revokeFlags);
    ncclResult_t ncclCommSplit(ncclComm_t comm, int color, int key, *mut ncclComm_t newcomm, *mut ncclConfig_t config);
    ncclResult_t ncclCommShrink(ncclComm_t comm, *mut int excludeRanksList, int excludeRanksCount, *mut ncclComm_t newcomm, *mut ncclConfig_t config, int shrinkFlags);
    ncclResult_t pncclCommShrink(ncclComm_t comm, *mut int excludeRanksList, int excludeRanksCount, *mut ncclComm_t newcomm, *mut ncclConfig_t config, int shrinkFlags);
    ncclResult_t ncclCommGetUniqueId(ncclComm_t comm, *mut ncclUniqueId uniqueId);
    ncclResult_t ncclCommGrow(ncclComm_t comm, int nRanks, *const ncclUniqueId uniqueId, int rank, *mut ncclComm_t newcomm, *mut ncclConfig_t config);
    ncclResult_t ncclCommInitRankScalable(*mut ncclComm_t newcomm, int nranks, int myrank, int nId, *mut ncclUniqueId commIds, *mut ncclConfig_t config);
    *const char ncclGetErrorString(ncclResult_t result);
    *const char ncclGetLastError(ncclComm_t comm);
    #[deprecated = "ncclResetDebugInit is not supported as part of the NCCL API and will be removed in the future", cfg]
    rvoid ncclResetDebugInit();
    ncclResult_t ncclCommGetAsyncError(ncclComm_t comm, *mut ncclResult_t asyncError);
    ncclResult_t ncclCommCount(ncclComm_t comm, *mut int count);
    ncclResult_t ncclCommCuDevice(ncclComm_t comm, *mut int device);
    ncclResult_t ncclCommUserRank(ncclComm_t comm, *mut int rank);
    ncclResult_t ncclCommRegister(ncclComm_t comm, *mut void buff, size_t size, *mut *mut void handle);
    ncclResult_t ncclCommDeregister(ncclComm_t comm, *mut void handle);
    ncclResult_t ncclCommSuspend(ncclComm_t comm, int flags);
    ncclResult_t ncclCommResume(ncclComm_t comm);
    ncclResult_t ncclCommMemStats(ncclComm_t comm, ncclCommMemStat_t stat, *mut uint64_t value);
    #[since = 7 .2, "7.2"]
    ncclResult_t ncclCommWindowRegister(ncclComm_t comm, *mut void buff, size_t size, *mut ncclWindow_t win, int winFlags);
    #[since = 7 .2, "7.2"]
    ncclResult_t ncclCommWindowDeregister(ncclComm_t comm, ncclWindow_t win);
    #[since = 7 .2, "7.2"]
    ncclResult_t ncclWinGetUserPtr(ncclComm_t comm, ncclWindow_t win, *mut *mut void outUserPtr);
    #[since = 7 .2, "7.2"]
    ncclResult_t pncclWinGetUserPtr(ncclComm_t comm, ncclWindow_t win, *mut *mut void outUserPtr);
    ncclResult_t ncclRedOpCreatePreMulSum(*mut ncclRedOp_t op, *mut void scalar, ncclDataType_t datatype, ncclScalarResidence_t residence, ncclComm_t comm);
    ncclResult_t ncclRedOpDestroy(ncclRedOp_t op, ncclComm_t comm);
    ncclResult_t ncclReduce(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclRedOp_t op, int root, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclBcast(*mut void buff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclBroadcast(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclAllReduce(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclRedOp_t op, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclAllReduceWithBias(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclRedOp_t op, ncclComm_t comm, hipStream_t stream, *const void acc);
    ncclResult_t ncclReduceScatter(*const void sendbuff, *mut void recvbuff, size_t recvcount, ncclDataType_t datatype, ncclRedOp_t op, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclAllGather(*const void sendbuff, *mut void recvbuff, size_t sendcount, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclAlltoAll(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclAlltoAllv(*const void sendbuff, *const size_t sendcounts, *const size_t sdispls, *mut void recvbuff, *const size_t recvcounts, *const size_t rdispls, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclGather(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclScatter(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream);
    #[deprecated = "ncclAllToAll is replaced with ncclAlltoAll and will be removed in the future", cfg]
    ncclResult_t ncclAllToAll(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream);
    #[deprecated = "ncclAllToAllv is replaced with ncclAlltoAllv and will be removed in the future", cfg]
    ncclResult_t ncclAllToAllv(*const void sendbuff, *const size_t sendcounts, *const size_t sdispls, *mut void recvbuff, *const size_t recvcounts, *const size_t rdispls, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclAllReduceConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclRedOp_t op, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclAllReduceConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclRedOp_t op, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclBroadcastConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclBroadcastConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclReduceConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclRedOp_t op, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclReduceConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclRedOp_t op, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclAllGatherConfig(*const void sendbuff, *mut void recvbuff, size_t sendcount, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclAllGatherConfig(*const void sendbuff, *mut void recvbuff, size_t sendcount, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclReduceScatterConfig(*const void sendbuff, *mut void recvbuff, size_t recvcount, ncclDataType_t datatype, ncclRedOp_t op, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclReduceScatterConfig(*const void sendbuff, *mut void recvbuff, size_t recvcount, ncclDataType_t datatype, ncclRedOp_t op, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclAlltoAllConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclAlltoAllConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclGatherConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclGatherConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclScatterConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t pncclScatterConfig(*const void sendbuff, *mut void recvbuff, size_t count, ncclDataType_t datatype, int root, ncclComm_t comm, hipStream_t stream, *const ncclCollConfig_t config);
    ncclResult_t ncclSend(*const void sendbuff, size_t count, ncclDataType_t datatype, int peer, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclRecv(*mut void recvbuff, size_t count, ncclDataType_t datatype, int peer, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclPutSignal(*const void localbuff, size_t count, ncclDataType_t datatype, int peer, ncclWindow_t peerWin, size_t peerWinOffset, int sigIdx, int ctx, uint flags, ncclComm_t comm, hipStream_t stream);
    ncclResult_t pncclPutSignal(*const void localbuff, size_t count, ncclDataType_t datatype, int peer, ncclWindow_t peerWin, size_t peerWinOffset, int sigIdx, int ctx, uint flags, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclSignal(int peer, int sigIdx, int ctx, uint flags, ncclComm_t comm, hipStream_t stream);
    ncclResult_t pncclSignal(int peer, int sigIdx, int ctx, uint flags, ncclComm_t comm, hipStream_t stream);
    ncclResult_t ncclWaitSignal(int nDesc, *mut ncclWaitSignalDesc_t signalDescs, ncclComm_t comm, hipStream_t stream);
    ncclResult_t pncclWaitSignal(int nDesc, *mut ncclWaitSignalDesc_t signalDescs, ncclComm_t comm, hipStream_t stream);
    ncclResult_t mscclLoadAlgo(*const char mscclAlgoFilePath, *mut mscclAlgoHandle_t mscclAlgoHandle, int rank);
}
