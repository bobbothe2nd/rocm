use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hipfile : "hipfile";
    dev hipfile_ _exists pastey::paste;

    ssize_t hipFileRead(hipFileHandle_t fh, *mut void buffer_base, size_t size, hoff_t file_offset, hoff_t buffer_offset);
    ssize_t hipFileWrite(hipFileHandle_t fh, *const void buffer_base, size_t size, hoff_t file_offset, hoff_t buffer_offset);
    hipFileError_t hipFileDriverOpen();
    hipFileError_t hipFileDriverClose();
    int64_t hipFileUseCount();
    hipFileError_t hipFileDriverGetProperties(*mut hipFileDriverProps_t props);
    hipFileError_t hipFileDriverSetPollMode(bool poll, size_t poll_threshold_size);
    hipFileError_t hipFileDriverSetMaxDirectIOSize(size_t max_direct_io_size);
    hipFileError_t hipFileDriverSetMaxCacheSize(size_t max_cache_size);
    hipFileError_t hipFileDriverSetMaxPinnedMemSize(size_t max_pinned_size);
    hipFileError_t hipFileGetVersion(*mut uint major, *mut uint minor, *mut uint patch);
    hipFileError_t hipFileGetParameterSizeT(hipFileSizeTConfigParameter_t param, *mut size_t value);
    hipFileError_t hipFileGetParameterBool(hipFileBoolConfigParameter_t param, *mut bool value);
    hipFileError_t hipFileGetParameterString(hipFileStringConfigParameter_t param, *mut char desc_str, int len);
    hipFileError_t hipFileSetParameterSizeT(hipFileSizeTConfigParameter_t param, size_t value);
    hipFileError_t hipFileSetParameterBool(hipFileBoolConfigParameter_t param, bool value);
    hipFileError_t hipFileSetParameterString(hipFileStringConfigParameter_t param, *const char desc_str);
    hipFileError_t hipFileHandleRegister(*mut hipFileHandle_t fh, *mut hipFileDescr_t descr);
    rvoid hipFileHandleDeregister(hipFileHandle_t fh);
    hipFileError_t hipFileBufRegister(*const void buffer_base, size_t length, int flags);
    hipFileError_t hipFileBufDeregister(*const void buffer_base);
    hipFileError_t hipFileReadAsync(hipFileHandle_t fh, *mut void buffer_base, *mut size_t size_p, *mut hoff_t file_offset_p, *mut hoff_t buffer_offset_p, *mut ssize_t bytes_read_p, hipStream_t stream);
    hipFileError_t hipFileWriteAsync(hipFileHandle_t fh, *mut void buffer_base, *mut size_t size_p, *mut hoff_t file_offset_p, *mut hoff_t buffer_offset_p, *mut ssize_t bytes_written_p, hipStream_t stream);
    hipFileError_t hipFileStreamRegister(hipStream_t stream, uint flags);
    hipFileError_t hipFileStreamDeregister(hipStream_t stream);
    hipFileError_t hipFileBatchIOSetUp(*mut hipFileBatchHandle_t batch_idp, uint max_nr);
    hipFileError_t hipFileBatchIOSubmit(hipFileBatchHandle_t batch_idp, uint nr, *mut hipFileIOParams_t iocbp, uint flags);
    hipFileError_t hipFileBatchIOGetStatus(hipFileBatchHandle_t batch_idp, uint min_nr, *mut uint nr, *mut hipFileIOEvents_t iocbp, *mut timespec timeout);
    hipFileError_t hipFileBatchIOCancel(hipFileBatchHandle_t batch_idp);
    rvoid hipFileBatchIODestroy(hipFileBatchHandle_t batch_idp);
    hipFileError_t hipFileGetStatsL1(*mut hipFileStatsLevel1_t stats);
    hipFileError_t hipFileGetStatsL2(*mut hipFileStatsLevel2_t stats);
    hipFileError_t hipFileGetStatsL3(*mut hipFileStatsLevel3_t stats);
}
