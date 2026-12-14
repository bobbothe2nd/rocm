impl hipError_t {
    /// Successful completion.
    pub const hipSuccess: hipError_t = hipError_t(0);
    /// One or more of the parameters passed to the API call is NULL
    /// < or not in an acceptable range.
    pub const hipErrorInvalidValue: hipError_t = hipError_t(1);
    /// out of memory range.
    pub const hipErrorOutOfMemory: hipError_t = hipError_t(2);
    /// Memory allocation error.
    pub const hipErrorMemoryAllocation: hipError_t = hipError_t(2);
    /// Invalid not initialized
    pub const hipErrorNotInitialized: hipError_t = hipError_t(3);
    pub const hipErrorInitializationError: hipError_t = hipError_t(3);
    /// Deinitialized
    pub const hipErrorDeinitialized: hipError_t = hipError_t(4);
    pub const hipErrorProfilerDisabled: hipError_t = hipError_t(5);
    pub const hipErrorProfilerNotInitialized: hipError_t = hipError_t(6);
    pub const hipErrorProfilerAlreadyStarted: hipError_t = hipError_t(7);
    pub const hipErrorProfilerAlreadyStopped: hipError_t = hipError_t(8);
    /// Invalide configuration
    pub const hipErrorInvalidConfiguration: hipError_t = hipError_t(9);
    /// Invalid pitch value
    pub const hipErrorInvalidPitchValue: hipError_t = hipError_t(12);
    /// Invalid symbol
    pub const hipErrorInvalidSymbol: hipError_t = hipError_t(13);
    /// Invalid Device Pointer
    pub const hipErrorInvalidDevicePointer: hipError_t = hipError_t(17);
    /// Invalid memory copy direction
    pub const hipErrorInvalidMemcpyDirection: hipError_t = hipError_t(21);
    pub const hipErrorInsufficientDriver: hipError_t = hipError_t(35);
    pub const hipErrorMissingConfiguration: hipError_t = hipError_t(52);
    pub const hipErrorPriorLaunchFailure: hipError_t = hipError_t(53);
    /// Invalid device function
    pub const hipErrorInvalidDeviceFunction: hipError_t = hipError_t(98);
    /// Call to hipGetDeviceCount returned 0 devices
    pub const hipErrorNoDevice: hipError_t = hipError_t(100);
    /// DeviceID must be in range from 0 to compute-devices.
    pub const hipErrorInvalidDevice: hipError_t = hipError_t(101);
    /// Invalid image
    pub const hipErrorInvalidImage: hipError_t = hipError_t(200);
    /// Produced when input context is invalid.
    pub const hipErrorInvalidContext: hipError_t = hipError_t(201);
    pub const hipErrorContextAlreadyCurrent: hipError_t = hipError_t(202);
    pub const hipErrorMapFailed: hipError_t = hipError_t(205);
    /// Produced when the IPC memory attach failed from ROCr.
    pub const hipErrorMapBufferObjectFailed: hipError_t = hipError_t(205);
    pub const hipErrorUnmapFailed: hipError_t = hipError_t(206);
    pub const hipErrorArrayIsMapped: hipError_t = hipError_t(207);
    pub const hipErrorAlreadyMapped: hipError_t = hipError_t(208);
    pub const hipErrorNoBinaryForGpu: hipError_t = hipError_t(209);
    pub const hipErrorAlreadyAcquired: hipError_t = hipError_t(210);
    pub const hipErrorNotMapped: hipError_t = hipError_t(211);
    pub const hipErrorNotMappedAsArray: hipError_t = hipError_t(212);
    pub const hipErrorNotMappedAsPointer: hipError_t = hipError_t(213);
    pub const hipErrorECCNotCorrectable: hipError_t = hipError_t(214);
    /// Unsupported limit
    pub const hipErrorUnsupportedLimit: hipError_t = hipError_t(215);
    /// The context is already in use
    pub const hipErrorContextAlreadyInUse: hipError_t = hipError_t(216);
    pub const hipErrorPeerAccessUnsupported: hipError_t = hipError_t(217);
    /// In CUDA DRV, it is CUDA_ERROR_INVALID_PTX
    pub const hipErrorInvalidKernelFile: hipError_t = hipError_t(218);
    pub const hipErrorInvalidGraphicsContext: hipError_t = hipError_t(219);
    /// Invalid source.
    pub const hipErrorInvalidSource: hipError_t = hipError_t(300);
    /// the file is not found.
    pub const hipErrorFileNotFound: hipError_t = hipError_t(301);
    pub const hipErrorSharedObjectSymbolNotFound: hipError_t = hipError_t(302);
    /// Failed to initialize shared object.
    pub const hipErrorSharedObjectInitFailed: hipError_t = hipError_t(303);
    /// Not the correct operating system
    pub const hipErrorOperatingSystem: hipError_t = hipError_t(304);
    /// Invalide handle
    pub const hipErrorInvalidHandle: hipError_t = hipError_t(400);
    /// Resource handle (hipEvent_t or hipStream_t) invalid.
    pub const hipErrorInvalidResourceHandle: hipError_t = hipError_t(400);
    /// Resource required is not in a valid state to perform operation.
    pub const hipErrorIllegalState: hipError_t = hipError_t(401);
    /// Not found
    pub const hipErrorNotFound: hipError_t = hipError_t(500);
    /// Indicates that asynchronous operations enqueued earlier are not
    /// < ready.  This is not actually an error, but is used to distinguish
    /// < from hipSuccess (which indicates completion).  APIs that return
    /// < this error include hipEventQuery and hipStreamQuery.
    pub const hipErrorNotReady: hipError_t = hipError_t(600);
    pub const hipErrorIllegalAddress: hipError_t = hipError_t(700);
    /// Out of resources error.
    pub const hipErrorLaunchOutOfResources: hipError_t = hipError_t(701);
    /// Timeout for the launch.
    pub const hipErrorLaunchTimeOut: hipError_t = hipError_t(702);
    /// Peer access was already enabled from the current
    /// < device.
    pub const hipErrorPeerAccessAlreadyEnabled: hipError_t = hipError_t(704);
    /// Peer access was never enabled from the current device.
    pub const hipErrorPeerAccessNotEnabled: hipError_t = hipError_t(705);
    /// The process is active.
    pub const hipErrorSetOnActiveProcess: hipError_t = hipError_t(708);
    /// The context is already destroyed
    pub const hipErrorContextIsDestroyed: hipError_t = hipError_t(709);
    /// Produced when the kernel calls assert.
    pub const hipErrorAssert: hipError_t = hipError_t(710);
    /// Produced when trying to lock a page-locked
    /// < memory.
    pub const hipErrorHostMemoryAlreadyRegistered: hipError_t = hipError_t(712);
    /// Produced when trying to unlock a non-page-locked
    /// < memory.
    pub const hipErrorHostMemoryNotRegistered: hipError_t = hipError_t(713);
    /// An exception occurred on the device while executing a kernel.
    pub const hipErrorLaunchFailure: hipError_t = hipError_t(719);
    /// This error indicates that the number of blocks
    /// < launched per grid for a kernel that was launched
    /// < via cooperative launch APIs exceeds the maximum
    /// < number of allowed blocks for the current device.
    pub const hipErrorCooperativeLaunchTooLarge: hipError_t = hipError_t(720);
    /// The attempted operation is not permitted, typically because the
    /// < resource is owned by another object that is responsible for
    /// < releasing it.
    pub const hipErrorNotPermitted: hipError_t = hipError_t(800);
    /// Produced when the hip API is not supported/implemented
    pub const hipErrorNotSupported: hipError_t = hipError_t(801);
    /// The operation is not permitted when the stream
    /// < is capturing.
    pub const hipErrorStreamCaptureUnsupported: hipError_t = hipError_t(900);
    /// The current capture sequence on the stream
    /// < has been invalidated due to a previous error.
    pub const hipErrorStreamCaptureInvalidated: hipError_t = hipError_t(901);
    /// The operation would have resulted in a merge of
    /// < two independent capture sequences.
    pub const hipErrorStreamCaptureMerge: hipError_t = hipError_t(902);
    /// The capture was not initiated in this stream.
    pub const hipErrorStreamCaptureUnmatched: hipError_t = hipError_t(903);
    /// The capture sequence contains a fork that was not
    /// < joined to the primary stream.
    pub const hipErrorStreamCaptureUnjoined: hipError_t = hipError_t(904);
    /// A dependency would have been created which crosses
    /// < the capture sequence boundary. Only implicit
    /// < in-stream ordering dependencies  are allowed
    /// < to cross the boundary
    pub const hipErrorStreamCaptureIsolation: hipError_t = hipError_t(905);
    /// The operation would have resulted in a disallowed
    /// < implicit dependency on a current capture sequence
    /// < from hipStreamLegacy.
    pub const hipErrorStreamCaptureImplicit: hipError_t = hipError_t(906);
    /// The operation is not permitted on an event which was last
    /// < recorded in a capturing stream.
    pub const hipErrorCapturedEvent: hipError_t = hipError_t(907);
    /// A stream capture sequence not initiated with
    /// < the hipStreamCaptureModeRelaxed argument to
    /// < hipStreamBeginCapture was passed to
    /// < hipStreamEndCapture in a different thread.
    pub const hipErrorStreamCaptureWrongThread: hipError_t = hipError_t(908);
    /// This error indicates that the graph update
    /// < not performed because it included changes which
    /// < violated constraintsspecific to instantiated graph
    /// < update.
    pub const hipErrorGraphExecUpdateFailure: hipError_t = hipError_t(910);
    /// Invalid channel descriptor.
    pub const hipErrorInvalidChannelDescriptor: hipError_t = hipError_t(911);
    /// Invalid texture.
    pub const hipErrorInvalidTexture: hipError_t = hipError_t(912);
    /// Resource type is not valid for the operation.
    pub const hipErrorInvalidResourceType: hipError_t = hipError_t(914);
    /// Resource configuration is not valid for
    /// < the operation.
    pub const hipErrorInvalidResourceConfiguration: hipError_t = hipError_t(915);
    /// The stream is detached.
    pub const hipErrorStreamDetached: hipError_t = hipError_t(916);
    /// Unknown error.
    pub const hipErrorUnknown: hipError_t = hipError_t(999);
    /// HSA runtime memory call returned error.  Typically not seen
    /// < in production systems.
    pub const hipErrorRuntimeMemory: hipError_t = hipError_t(1052);
    /// HSA runtime call other than memory returned error.  Typically
    /// < not seen in production systems.
    pub const hipErrorRuntimeOther: hipError_t = hipError_t(1053);
    /// The specified cluster size is invalid, for instance
    /// < when passing launch configurations to occupancy
    /// < calculations
    pub const hipErrorInvalidClusterSize: hipError_t = hipError_t(1054);
    /// Marker that more error codes are needed.
    pub const hipErrorTbd: hipError_t = hipError_t(1055);
}
#[repr(transparent)]
/// HIP error type
///
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipError_t(pub u32);
pub type USHORT = ::core::ffi::c_ushort;
pub type CHAR = ::core::ffi::c_char;
pub type ADDRESS_FAMILY = USHORT;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct sockaddr {
    pub sa_family: ADDRESS_FAMILY,
    pub sa_data: [CHAR; 14usize],
}
pub type hoff_t = ::core::ffi::c_longlong;
impl hipFileOpError {
    ///!< hipFile operation completed successfully
    pub const hipFileSuccess: hipFileOpError = hipFileOpError(0);
    ///!< GPU IO driver is not loaded
    pub const hipFileDriverNotInitialized: hipFileOpError = hipFileOpError(5001);
    ///!< Invalid GPU IO driver property provided
    pub const hipFileDriverInvalidProps: hipFileOpError = hipFileOpError(5002);
    ///!< GPU IO driver property value is unsupported
    pub const hipFileDriverUnsupportedLimit: hipFileOpError = hipFileOpError(5003);
    ///!< hipFile version does not match GPU IO driver version
    pub const hipFileDriverVersionMismatch: hipFileOpError = hipFileOpError(5004);
    ///!< Unable to read the GPU IO driver version
    pub const hipFileDriverVersionReadError: hipFileOpError = hipFileOpError(5005);
    ///!< GPU IO driver is closing and not accepting new requests
    pub const hipFileDriverClosing: hipFileOpError = hipFileOpError(5006);
    ///!< hipFile is not supported on the current platform
    pub const hipFilePlatformNotSupported: hipFileOpError = hipFileOpError(5007);
    ///!< hipFile is not supported on the selected file
    pub const hipFileIONotSupported: hipFileOpError = hipFileOpError(5008);
    ///!< The selected GPU does not support hipFile
    pub const hipFileDeviceNotSupported: hipFileOpError = hipFileOpError(5009);
    ///!< GPU IO driver error
    pub const hipFileDriverError: hipFileOpError = hipFileOpError(5010);
    ///!< GPU driver error: Inspect the hipError_t value for additional information
    pub const hipFileHipDriverError: hipFileOpError = hipFileOpError(5011);
    ///!< Invalid GPU pointer
    pub const hipFileHipPointerInvalid: hipFileOpError = hipFileOpError(5012);
    ///!< Memory type backing pointer is incompatible with hipFile
    pub const hipFileHipMemoryTypeInvalid: hipFileOpError = hipFileOpError(5013);
    ///!< Pointer range exceeds allocated memory region
    pub const hipFileHipPointerRangeError: hipFileOpError = hipFileOpError(5014);
    ///!< GPU driver context mismatch
    pub const hipFileHipContextMismatch: hipFileOpError = hipFileOpError(5015);
    ///!< Accessing memory beyond pinned memory buffer
    pub const hipFileInvalidMappingSize: hipFileOpError = hipFileOpError(5016);
    ///!< Accessing memory beyond mapped memory region
    pub const hipFileInvalidMappingRange: hipFileOpError = hipFileOpError(5017);
    ///!< Unsupported file type
    pub const hipFileInvalidFileType: hipFileOpError = hipFileOpError(5018);
    ///!< Unsupported file open flags
    pub const hipFileInvalidFileOpenFlag: hipFileOpError = hipFileOpError(5019);
    ///!< O_DIRECT flag not set
    pub const hipFileDIONotSet: hipFileOpError = hipFileOpError(5020);
    ///!< One or more arguments have an invalid value
    pub const hipFileInvalidValue: hipFileOpError = hipFileOpError(5022);
    ///!< Device pointer is already registered
    pub const hipFileMemoryAlreadyRegistered: hipFileOpError = hipFileOpError(5023);
    ///!< Device pointer is not registered
    pub const hipFileMemoryNotRegistered: hipFileOpError = hipFileOpError(5024);
    ///!< Permission error on device or file access
    pub const hipFilePermissionDenied: hipFileOpError = hipFileOpError(5025);
    ///!< GPU IO driver is already open
    pub const hipFileDriverAlreadyOpen: hipFileOpError = hipFileOpError(5026);
    ///!< File handle for GPU IO is not registered
    pub const hipFileHandleNotRegistered: hipFileOpError = hipFileOpError(5027);
    ///!< File handle for GPU IO is already registered
    pub const hipFileHandleAlreadyRegistered: hipFileOpError = hipFileOpError(5028);
    ///!< Selected device not found
    pub const hipFileDeviceNotFound: hipFileOpError = hipFileOpError(5029);
    ///!< Internal GPU IO library error
    pub const hipFileInternalError: hipFileOpError = hipFileOpError(5030);
    ///!< Unable to obtain a new file descriptor
    pub const hipFileGetNewFDFailed: hipFileOpError = hipFileOpError(5031);
    ///!< GPU IO driver initialization error
    pub const hipFileDriverSetupError: hipFileOpError = hipFileOpError(5033);
    ///!< GPU IO config file prohibits GPU IO on specified file
    pub const hipFileIODisabled: hipFileOpError = hipFileOpError(5034);
    ///!< Failed to submit request for batch operation
    pub const hipFileBatchSubmitFailed: hipFileOpError = hipFileOpError(5035);
    ///!< Failed to allocate pinned device memory
    pub const hipFileGPUMemoryPinningFailed: hipFileOpError = hipFileOpError(5036);
    ///!< Batch operation queue is full
    pub const hipFileBatchFull: hipFileOpError = hipFileOpError(5037);
    ///!< hipFile async IO is not supported
    pub const hipFileAsyncNotSupported: hipFileOpError = hipFileOpError(5038);
    ///!< Internal flag to mark largest hipFile error code
    pub const hipFileIOMaxError: hipFileOpError = hipFileOpError(5039);
}
#[repr(transparent)]
/// hipFile function return codes
/// @ingroup error
///
/// An error code of -1 indicates that a C or POSIX error has occurred and
/// errno is likely to have been set.
///
/// @note HIPFILE_BASE_ERR + 21 and 32 are intentionally omitted.
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileOpError(pub ::core::ffi::c_int);
/// hipFile function return codes
/// @ingroup error
///
/// An error code of -1 indicates that a C or POSIX error has occurred and
/// errno is likely to have been set.
///
/// @note HIPFILE_BASE_ERR + 21 and 32 are intentionally omitted.
pub use self::hipFileOpError as hipFileOpError_t;
/// Error status returned from hipFile API calls
/// @ingroup error
///
/// @note This struct has the `[[nodiscard]]` attribute in C++ >= 17 and
///       C >= 23 so unhandled return values will generate warnings
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileError {
    ///!< Errors related to hipFile or the GPU IO driver
    pub err: hipFileOpError_t,
    ///!< Errors related to the GPU driver
    pub hip_drv_err: hipError_t,
}
/// Error status returned from hipFile API calls
/// @ingroup error
///
/// @note This struct has the `[[nodiscard]]` attribute in C++ >= 17 and
///       C >= 23 so unhandled return values will generate warnings
pub type hipFileError_t = hipFileError;
impl hipFileDriverStatusFlags {
    ///!< Lustre is supported
    pub const hipFileLustreSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(0);
    ///!< Weka is supported
    pub const hipFileWekaFSSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(1);
    ///!< NFS is supported
    pub const hipFileNFSSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(2);
    ///!< GPFS/IBM Storage Scale is supported
    pub const hipFileGPFSSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(3);
    ///!< Local NVMe is supported
    pub const hipFileNVMeSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(4);
    ///!< NVMeoF is supported
    pub const hipFileNVMeoFSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(5);
    ///!< SCSI is supported
    pub const hipFileSCSISupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(6);
    ///!< ScaleFlux CSD is supported
    pub const hipFileScaleFluxCSDSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(7);
    ///!< NVMesh is supported
    pub const hipFileNVMeshSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(8);
    ///!< BeeGFS is supported
    pub const hipFileBeeGFSSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(9);
    ///!< NVMeP2P is supported
    pub const hipFileNVMeP2PSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(11);
    ///!< ScateFS is supported
    pub const hipFileScatefsSupported: hipFileDriverStatusFlags = hipFileDriverStatusFlags(12);
}
#[repr(transparent)]
/// Filesystems/storage protocols supported by GPU IO on this system
/// @ingroup driver
///
/// @note Value 10 is reserved for YRCloudFile
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileDriverStatusFlags(pub ::core::ffi::c_int);
/// Filesystems/storage protocols supported by GPU IO on this system
/// @ingroup driver
///
/// @note Value 10 is reserved for YRCloudFile
pub use self::hipFileDriverStatusFlags as hipFileDriverStatusFlags_t;
impl hipFileDriverControlFlags {
    ///!< Enable polling for IO completion
    pub const hipFileUsePollMode: hipFileDriverControlFlags = hipFileDriverControlFlags(0);
    ///!< Allow GPU IO to fall back to POSIX IO
    pub const hipFileAllowCompatMode: hipFileDriverControlFlags = hipFileDriverControlFlags(1);
}
#[repr(transparent)]
/// Control flags for passing to the GPU IO driver
/// @ingroup driver
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileDriverControlFlags(pub ::core::ffi::c_int);
/// Control flags for passing to the GPU IO driver
/// @ingroup driver
pub use self::hipFileDriverControlFlags as hipFileDriverControlFlags_t;
impl hipFileFeatureFlags {
    ///!< RDMA dynamic routing is supported
    pub const hipFileDynRoutingSupported: hipFileFeatureFlags = hipFileFeatureFlags(0);
    ///!< Batch operations are supported
    pub const hipFileBatchIOSupported: hipFileFeatureFlags = hipFileFeatureFlags(1);
    ///!< Streams are supported
    pub const hipFileStreamsSupported: hipFileFeatureFlags = hipFileFeatureFlags(2);
    ///!< Parallel IO is supported
    pub const hipFileParallelIOSupported: hipFileFeatureFlags = hipFileFeatureFlags(3);
}
#[repr(transparent)]
/// GPU IO Transport & Features supported by the system
/// @ingroup driver
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileFeatureFlags(pub ::core::ffi::c_int);
/// GPU IO Transport & Features supported by the system
/// @ingroup driver
pub use self::hipFileFeatureFlags as hipFileFeatureFlags_t;
/// GPU IO configuration
/// @ingroup driver
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileDriverProps {
    pub nvfs: hipFileDriverProps__bindgen_ty_1,
    ///!< Bitfield that maps to hipFileFeatureFlags_t
    pub feature_flags: ::core::ffi::c_uint,
    ///!< Maximum amount of GPU memory (in KiB) that can be used for bounce
    /// !< buffers
    pub max_device_cache_size: u64,
    ///!< Amount of GPU memory (in KiB) allocated for each bounce buffer
    pub per_buffer_cache_size: u64,
    ///!< Maximum amount of GPU memory (in KiB) that can be pinned
    pub max_device_pinned_mem_size: u64,
    ///!< Maximum number of batch operations that can be submitted at once
    pub max_batch_io_count: ::core::ffi::c_uint,
    ///!< Timeout (in msec) for a batch operation to complete
    pub max_batch_io_timeout_msecs: ::core::ffi::c_uint,
}
/// GPU IO Driver Configuration
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileDriverProps__bindgen_ty_1 {
    ///!< Major version of the GPU IO driver
    pub major_version: ::core::ffi::c_uint,
    ///!< Minor version of the GPU IO driver
    pub minor_version: ::core::ffi::c_uint,
    ///!< Maximum IO size (in KiB) for which polling is used when poll mode is
    /// !< enabled
    pub poll_thresh_size: u64,
    ///!< Maximum IO size (in KiB) used by the GPU IO driver
    pub max_direct_io_size: u64,
    ///!< Bitfield that maps to hipFileDriverStatusFlags_t
    pub driver_status_flags: ::core::ffi::c_uint,
    ///!< Bitfield that maps to hipFileDriverControlFlags_t
    pub driver_control_flags: ::core::ffi::c_uint,
}
/// GPU IO configuration
/// @ingroup driver
pub type hipFileDriverProps_t = hipFileDriverProps;
/// Userspace RDMA configuration
/// @ingroup rdma
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileRDMAInfo {
    ///!< Version of the RDMA API to use
    pub version: ::core::ffi::c_int,
    ///!< Length of the description string
    pub desc_len: ::core::ffi::c_int,
    ///!< Describes the configuration of the RDMA operation
    pub desc_str: *const ::core::ffi::c_char,
}
/// Userspace RDMA configuration
/// @ingroup rdma
pub type hipFileRDMAInfo_t = hipFileRDMAInfo;
/// IO operations for RDMA filesystems
/// @ingroup file
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileFSOps {
    /// Type of remote FS used. If NULL, use fstat to discover.
    pub fs_type: ::std::option::Option<
        unsafe extern "C" fn(handle: *mut ::core::ffi::c_void) -> *const ::core::ffi::c_char,
    >,
    /// Get a list of host RDMA addresses. If NULL, use any address.
    pub getRDMADeviceList: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::core::ffi::c_void,
            hostaddrs: *mut *mut sockaddr,
        ) -> ::core::ffi::c_int,
    >,
    /// Get the assigned priority of an RDMA device. If -1, there is no preference.
    pub getRDMADevicePriority: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::core::ffi::c_void,
            arg1: *mut ::core::ffi::c_char,
            arg2: usize,
            arg3: hoff_t,
            hostaddr: *mut sockaddr,
        ) -> ::core::ffi::c_int,
    >,
    /// Read from the remote filesystem. If NULL, use the Linux VFS.
    pub read: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::core::ffi::c_void,
            arg1: *mut ::core::ffi::c_char,
            arg2: usize,
            arg3: hoff_t,
            arg4: *mut hipFileRDMAInfo_t,
        ) -> isize,
    >,
    /// Write to the remote filesystem. If NULL, use the Linux VFS.
    pub write: ::std::option::Option<
        unsafe extern "C" fn(
            handle: *mut ::core::ffi::c_void,
            arg1: *const ::core::ffi::c_char,
            arg2: usize,
            arg3: hoff_t,
            arg4: *mut hipFileRDMAInfo_t,
        ) -> isize,
    >,
}
/// IO operations for RDMA filesystems
/// @ingroup file
pub type hipFileFSOps_t = hipFileFSOps;
impl hipFileFileHandleType {
    ///!< POSIX file descriptor
    pub const hipFileHandleTypeOpaqueFD: hipFileFileHandleType = hipFileFileHandleType(1);
    ///!< Win32 HANDLE file handle
    pub const hipFileHandleTypeOpaqueWin32: hipFileFileHandleType = hipFileFileHandleType(2);
    ///!< Userspace RDMA filesystem
    pub const hipFileHandleTypeUserspaceFS: hipFileFileHandleType = hipFileFileHandleType(3);
}
#[repr(transparent)]
/// Type of file handle being used
/// @ingroup file
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileFileHandleType(pub ::core::ffi::c_int);
/// Type of file handle being used
/// @ingroup file
pub use self::hipFileFileHandleType as hipFileFileHandleType_t;
/// Top-level structure for performing GPU IO
/// @ingroup file
///
///  hipFileHandleTypeOpaqueFD    -> handle.fd non-negative, fs_ops ignored
///  hipFileHandleTypeOpaqueWin32 -> handle.hFile non-NULL, fs_ops ignored
///  hipFileHandleTypeUserspaceFS -> handle.fd non-negative, fs_ops non-NULL
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipFileDescr {
    ///!< Type of file handle being used
    pub type_: hipFileFileHandleType_t,
    ///!< Union containing the OS-specific file handle
    pub handle: hipFileDescr__bindgen_ty_1,
    ///!< Userspace RDMA filesystem operations
    pub fs_ops: *const hipFileFSOps_t,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipFileDescr__bindgen_ty_1 {
    ///!< POSIX file descriptor
    pub fd: ::core::ffi::c_int,
    ///!< Win32 HANDLE file handle
    pub hFile: *mut ::core::ffi::c_void,
}
/// Top-level structure for performing GPU IO
/// @ingroup file
///
///  hipFileHandleTypeOpaqueFD    -> handle.fd non-negative, fs_ops ignored
///  hipFileHandleTypeOpaqueWin32 -> handle.hFile non-NULL, fs_ops ignored
///  hipFileHandleTypeUserspaceFS -> handle.fd non-negative, fs_ops non-NULL
pub type hipFileDescr_t = hipFileDescr;
/// Opaque file handle used by the GPU IO driver/library
/// @ingroup file
pub type hipFileHandle_t = *mut ::core::ffi::c_void;
impl hipFileOpcode {
    ///!< Read batch IO operation
    pub const hipFileBatchRead: hipFileOpcode = hipFileOpcode(0);
    ///!< Write batch IO operation
    pub const hipFileBatchWrite: hipFileOpcode = hipFileOpcode(1);
}
#[repr(transparent)]
/// The direction of data movement in a batch IO request
/// @ingroup batch
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileOpcode(pub ::core::ffi::c_int);
/// The direction of data movement in a batch IO request
/// @ingroup batch
pub use self::hipFileOpcode as hipFileOpcode_t;
impl hipFileStatus {
    ///!< Batch IO operation pending acceptance
    pub const hipFileWaiting: hipFileStatus = hipFileStatus(1);
    ///!< Batch IO operation accepted and queued
    pub const hipFilePending: hipFileStatus = hipFileStatus(2);
    ///!< Batch IO operation was rejected for being invalid or could not be queued
    pub const hipFileInvalid: hipFileStatus = hipFileStatus(4);
    ///!< Batch IO operation was canceled
    pub const hipFileCanceled: hipFileStatus = hipFileStatus(8);
    ///!< Batch IO operation completed
    pub const hipFileComplete: hipFileStatus = hipFileStatus(16);
    ///!< Batch IO operation timed out
    pub const hipFileTimeout: hipFileStatus = hipFileStatus(32);
    ///!< Batch IO operation failed
    pub const hipFileFailed: hipFileStatus = hipFileStatus(64);
}
#[repr(transparent)]
/// The status of a batch IO operation
/// @ingroup batch
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileStatus(pub ::core::ffi::c_int);
/// The status of a batch IO operation
/// @ingroup batch
pub use self::hipFileStatus as hipFileStatus_t;
impl hipFileBatchMode {
    ///!< Normal batch IO operation
    pub const hipFileBatch: hipFileBatchMode = hipFileBatchMode(1);
}
#[repr(transparent)]
/// Mode of a batch IO operation
/// @ingroup batch
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileBatchMode(pub ::core::ffi::c_int);
/// Mode of a batch IO operation
/// @ingroup batch
pub use self::hipFileBatchMode as hipFileBatchMode_t;
/// Input parameters for a batch IO request
/// @ingroup batch
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub struct hipFileIOParams {
    ///!< Mode of the batch IO request
    pub mode: hipFileBatchMode_t,
    ///!< Wrapping union for batch IO parameters
    pub u: hipFileIOParams__bindgen_ty_1,
    ///!< Registered hipFile handle for the target file
    pub fh: hipFileHandle_t,
    ///!< Direction data is moving for the batch request
    pub opcode: hipFileOpcode_t,
    ///!< Optionally used to track IO operations (e.g. self-reference pointer)
    pub cookie: *mut ::core::ffi::c_void,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Copy, Clone)]
pub union hipFileIOParams__bindgen_ty_1 {
    ///!< Parameters for the read/write batch request
    pub batch: hipFileIOParams__bindgen_ty_1__bindgen_ty_1,
}
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileIOParams__bindgen_ty_1__bindgen_ty_1 {
    ///!< Base address of the GPU buffer where data should be read/written
    pub devPtr_base: *mut ::core::ffi::c_void,
    ///!< Offset into the file that should be read/written
    pub file_offset: i64,
    ///!< Offset of the GPU buffer that should be read/written
    pub devPtr_offset: i64,
    ///!< Number of bytes to read or write
    pub size: usize,
}
/// Input parameters for a batch IO request
/// @ingroup batch
pub type hipFileIOParams_t = hipFileIOParams;
/// Status of a batch IO operation
/// @ingroup batch
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileIOEvents {
    ///!< Optionally used to track IO operations (e.g. pointer to corresponding hipFileIOParams)
    pub cookie: *mut ::core::ffi::c_void,
    ///!< Status of the batch IO operation
    pub status: hipFileStatus_t,
    ///!< Number of bytes transferred or error code. Cast to ssize_t to inspect.
    /// !< If non-negative, number of bytes transferred
    /// !< If negative, POSIX or hipFileOpError_t error
    pub ret: usize,
}
/// Status of a batch IO operation
/// @ingroup batch
pub type hipFileIOEvents_t = hipFileIOEvents;
/// Opaque batch operations handle
/// @ingroup batch
pub type hipFileBatchHandle_t = *mut ::core::ffi::c_void;
impl hipFileSizeTConfigParameter_t {
    ///!< Statistics
    pub const hipFileParamProfileStats: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(0);
    ///!< Max IO queue depth
    pub const hipFileParamExecutionMaxIOQueueDepth: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(1);
    ///!< Max number of IO threads
    pub const hipFileParamExecutionMaxIOThreads: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(2);
    ///!< Min IO threshold (KiB)
    pub const hipFileParamExecutionMinIOThresholdSizeKB: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(3);
    ///!< Max request parallelism
    pub const hipFileParamExecutionMaxRequestParallelism: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(4);
    ///!< Max direct IO size (KiB)
    pub const hipFileParamPropertiesMaxDirectIOSizeKB: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(5);
    ///!< Max device cache size (KiB)
    pub const hipFileParamPropertiesMaxDeviceCacheSizeKB: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(6);
    ///!< Max buffer cache size (KiB)
    pub const hipFileParamPropertiesPerBufferCacheSizeKB: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(7);
    ///!< Max device pinned memory size (KiB)
    pub const hipFileParamPropertiesMaxDevicePinnedMemSizeKB: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(8);
    ///!< IO batch size
    pub const hipFileParamPropertiesIOBatchsize: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(9);
    ///!< Poll threshold size (KiB)
    pub const hipFileParamPollthresholdSizeKB: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(10);
    ///!< Batch IO timeout (ms)
    pub const hipFileParamPropertiesBatchIOTimeoutMs: hipFileSizeTConfigParameter_t =
        hipFileSizeTConfigParameter_t(11);
}
#[repr(transparent)]
/// size_t configuration parameters
/// @ingroup core
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileSizeTConfigParameter_t(pub ::core::ffi::c_int);
impl hipFileBoolConfigParameter_t {
    ///!< Use poll mode
    pub const hipFileParamPropertiesUsePollMode: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(0);
    ///!< Allow compatibility mode
    pub const hipFileParamPropertiesAllowCompatMode: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(1);
    ///!< Force compatibility mode
    pub const hipFileParamForceCompatMode: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(2);
    ///!< Use aggressive checks in API calls
    pub const hipFileParamFsMiscApiCheckAggressive: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(3);
    ///!< Allow parallel IO execution
    pub const hipFileParamExecutionParallelIO: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(4);
    ///!< Use NVTX profiler
    pub const hipFileParamProfileNvtx: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(5);
    ///!< Allow system memory use
    pub const hipFileParamPropertiesAllowSystemMemory: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(6);
    ///!< Use P2P DMA
    pub const hipFileParamUsePcip2pdma: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(7);
    ///!< Prefer io_uring
    pub const hipFileParamPreferIOUring: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(8);
    ///!< Force O_DIRECT mode
    pub const hipFileParamForceOdirectMode: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(9);
    ///!< Skip topology detection
    pub const hipFileParamSkipTopologyDetection: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(10);
    ///!< Bypass stream memory operations
    pub const hipFileParamStreamMemopsBypass: hipFileBoolConfigParameter_t =
        hipFileBoolConfigParameter_t(11);
}
#[repr(transparent)]
/// Boolean configuration parameters
/// @ingroup core
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileBoolConfigParameter_t(pub ::core::ffi::c_int);
impl hipFileStringConfigParameter_t {
    ///!< Logging level
    pub const hipFileParamLoggingLevel: hipFileStringConfigParameter_t =
        hipFileStringConfigParameter_t(0);
    ///!< Logfile path
    pub const hipFileParamEnvLogfilePath: hipFileStringConfigParameter_t =
        hipFileStringConfigParameter_t(1);
    ///!< Logfile directory
    pub const hipFileParamLogDir: hipFileStringConfigParameter_t =
        hipFileStringConfigParameter_t(2);
}
#[repr(transparent)]
/// String configuration parameters
/// @ingroup core
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct hipFileStringConfigParameter_t(pub ::core::ffi::c_int);
/// Counter tracking successful and failed occurrences of an operation
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileOpCounter {
    ///!< Number of successful operations
    pub ok: u64,
    ///!< Number of failed operations
    pub err: u64,
}
/// Counter tracking successful and failed occurrences of an operation
pub type hipFileOpCounter_t = hipFileOpCounter;
/// Level 1 statistics: basic I/O and operation counters
///
/// Fields that hipFile does not track are zero-filled. Calculated fields
/// (bandwidth, average latency) are derived from the counters that are tracked.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileStatsLevel1 {
    ///!< Read operation counters
    pub read_ops: hipFileOpCounter_t,
    ///!< Write operation counters
    pub write_ops: hipFileOpCounter_t,
    ///!< File handle register operation counters
    pub hdl_register_ops: hipFileOpCounter_t,
    ///!< File handle deregister operation counters (zero-filled)
    pub hdl_deregister_ops: hipFileOpCounter_t,
    ///!< Buffer register operation counters
    pub buf_register_ops: hipFileOpCounter_t,
    ///!< Buffer deregister operation counters (zero-filled)
    pub buf_deregister_ops: hipFileOpCounter_t,
    ///!< Total bytes read
    pub read_bytes: u64,
    ///!< Total bytes written
    pub write_bytes: u64,
    ///!< Read bandwidth (bytes/sec): bytes / wall-clock busy time (union of
    /// !< overlapping IO intervals, not sum of per-IO latencies)
    pub read_bw_bytes_per_sec: u64,
    ///!< Write bandwidth (bytes/sec): bytes / wall-clock busy time (union of
    /// !< overlapping IO intervals, not sum of per-IO latencies)
    pub write_bw_bytes_per_sec: u64,
    ///!< Average read latency (us), derived from latency sum and op count
    pub read_lat_avg_us: u64,
    ///!< Average write latency (us), derived from latency sum and op count
    pub write_lat_avg_us: u64,
    ///!< Read operations per second (zero-filled)
    pub read_ops_per_sec: u64,
    ///!< Write operations per second (zero-filled)
    pub write_ops_per_sec: u64,
    ///!< Sum of read latencies (us); used for latency averages, not bandwidth
    pub read_lat_sum_us: u64,
    ///!< Sum of write latencies (us); used for latency averages, not bandwidth
    pub write_lat_sum_us: u64,
    ///!< Batch submit operation counters (zero-filled)
    pub batch_submit_ops: hipFileOpCounter_t,
    ///!< Batch complete operation counters (zero-filled)
    pub batch_complete_ops: hipFileOpCounter_t,
    ///!< Batch setup operation counters (zero-filled)
    pub batch_setup_ops: hipFileOpCounter_t,
    ///!< Batch cancel operation counters (zero-filled)
    pub batch_cancel_ops: hipFileOpCounter_t,
    ///!< Batch destroy operation counters (zero-filled)
    pub batch_destroy_ops: hipFileOpCounter_t,
    ///!< Batch enqueue operation counters (zero-filled)
    pub batch_enqueued_ops: hipFileOpCounter_t,
    ///!< POSIX batch enqueue operation counters (zero-filled)
    pub batch_posix_enqueued_ops: hipFileOpCounter_t,
    ///!< Batch process operation counters (zero-filled)
    pub batch_processed_ops: hipFileOpCounter_t,
    ///!< POSIX batch process operation counters (zero-filled)
    pub batch_posix_processed_ops: hipFileOpCounter_t,
    ///!< NVFS batch submit operation counters (zero-filled)
    pub batch_nvfs_submit_ops: hipFileOpCounter_t,
    ///!< P2P batch submit operation counters (zero-filled)
    pub batch_p2p_submit_ops: hipFileOpCounter_t,
    ///!< AIO batch submit operation counters (zero-filled)
    pub batch_aio_submit_ops: hipFileOpCounter_t,
    ///!< io_uring batch submit operation counters (zero-filled)
    pub batch_iouring_submit_ops: hipFileOpCounter_t,
    ///!< Mixed IO batch submit operation counters (zero-filled)
    pub batch_mixed_io_submit_ops: hipFileOpCounter_t,
    ///!< Total batch submit operation counters (zero-filled)
    pub batch_total_submit_ops: hipFileOpCounter_t,
    ///!< Total batch read bytes (zero-filled)
    pub batch_read_bytes: u64,
    ///!< Total batch write bytes (zero-filled)
    pub batch_write_bytes: u64,
    ///!< Batch read bandwidth (zero-filled)
    pub batch_read_bw_bytes: u64,
    ///!< Batch write bandwidth (zero-filled)
    pub batch_write_bw_bytes: u64,
    ///!< Average batch submit latency (zero-filled)
    pub batch_submit_lat_avg_us: u64,
    ///!< Average batch completion latency (zero-filled)
    pub batch_completion_lat_avg_us: u64,
    ///!< Batch submit operations per second (zero-filled)
    pub batch_submit_ops_per_sec: u64,
    ///!< Batch complete operations per second (zero-filled)
    pub batch_complete_ops_per_sec: u64,
    ///!< Sum of batch submit latencies (zero-filled)
    pub batch_submit_lat_sum_us: u64,
    ///!< Sum of batch completion latencies (zero-filled)
    pub batch_completion_lat_sum_us: u64,
    ///!< Last batch read bytes (zero-filled)
    pub last_batch_read_bytes: u64,
    ///!< Last batch write bytes (zero-filled)
    pub last_batch_write_bytes: u64,
}
/// Level 1 statistics: basic I/O and operation counters
///
/// Fields that hipFile does not track are zero-filled. Calculated fields
/// (bandwidth, average latency) are derived from the counters that are tracked.
pub type hipFileStatsLevel1_t = hipFileStatsLevel1;
/// Level 2 statistics: includes Level 1 plus I/O size histograms
///
/// The size histograms are zero-filled; hipFile tracks histograms with different
/// bucket boundaries that are not directly mappable to this format.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileStatsLevel2 {
    ///!< Level 1 statistics
    pub basic: hipFileStatsLevel1_t,
    ///!< Histogram of read sizes in KiB (zero-filled)
    pub read_size_kb_hist: [u64; 32usize],
    ///!< Histogram of write sizes in KiB (zero-filled)
    pub write_size_kb_hist: [u64; 32usize],
}
/// Level 2 statistics: includes Level 1 plus I/O size histograms
///
/// The size histograms are zero-filled; hipFile tracks histograms with different
/// bucket boundaries that are not directly mappable to this format.
pub type hipFileStatsLevel2_t = hipFileStatsLevel2;
/// Per-GPU statistics used in Level 3
///
/// Fields that hipFile does not track are zero-filled. The fastpath backend
/// maps to n_nvfs_reads / n_nvfs_writes, and the fallback backend maps
/// to n_posix_reads / n_posix_writes.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFilePerGpuStats {
    ///!< Raw 16-byte GPU UUID; zero-filled if the device cannot report one
    pub uuid: [::core::ffi::c_char; 16usize],
    ///!< Total bytes read
    pub read_bytes: u64,
    ///!< Read bandwidth (bytes/sec): bytes / per-GPU wall-clock busy time
    /// !< (union of overlapping IO intervals, not sum of per-IO durations)
    pub read_bw_bytes_per_sec: u64,
    ///!< Read utilization percentage (zero-filled)
    pub read_utilization: u64,
    ///!< Sum of per-IO read durations (us); used for latency averages, not bandwidth
    pub read_duration_us: u64,
    ///!< Total number of reads across all backends
    pub n_total_reads: u64,
    ///!< Number of PCIe P2P DMA reads (zero-filled)
    pub n_p2p_reads: u64,
    ///!< Number of fastpath reads
    pub n_nvfs_reads: u64,
    ///!< Number of fallback (POSIX) reads
    pub n_posix_reads: u64,
    ///!< Number of unaligned reads
    pub n_unaligned_reads: u64,
    ///!< Number of dynamic-routing reads (zero-filled)
    pub n_dr_reads: u64,
    ///!< Number of sparse regions (zero-filled)
    pub n_sparse_regions: u64,
    ///!< Number of inline regions (zero-filled)
    pub n_inline_regions: u64,
    ///!< Number of read errors
    pub n_reads_err: u64,
    ///!< Total bytes written
    pub write_bytes: u64,
    ///!< Write bandwidth (bytes/sec): bytes / per-GPU wall-clock busy time
    /// !< (union of overlapping IO intervals, not sum of per-IO durations)
    pub write_bw_bytes_per_sec: u64,
    ///!< Write utilization percentage (zero-filled)
    pub write_utilization: u64,
    ///!< Sum of per-IO write durations (us); used for latency averages, not bandwidth
    pub write_duration_us: u64,
    ///!< Total number of writes across all backends
    pub n_total_writes: u64,
    ///!< Number of PCIe P2P DMA writes (zero-filled)
    pub n_p2p_writes: u64,
    ///!< Number of fastpath writes
    pub n_nvfs_writes: u64,
    ///!< Number of fallback (POSIX) writes
    pub n_posix_writes: u64,
    ///!< Number of unaligned writes
    pub n_unaligned_writes: u64,
    ///!< Number of dynamic-routing writes (zero-filled)
    pub n_dr_writes: u64,
    ///!< Number of write errors
    pub n_writes_err: u64,
    ///!< Number of buffer registrations (global counter, not per-GPU)
    pub n_mmap: u64,
    ///!< Successful buffer registrations (same as n_mmap)
    pub n_mmap_ok: u64,
    ///!< Failed buffer registrations (zero-filled)
    pub n_mmap_err: u64,
    ///!< Number of buffer deregistrations (zero-filled)
    pub n_mmap_free: u64,
    ///!< Total bytes registered (zero-filled)
    pub reg_bytes: u64,
}
/// Per-GPU statistics used in Level 3
///
/// Fields that hipFile does not track are zero-filled. The fastpath backend
/// maps to n_nvfs_reads / n_nvfs_writes, and the fallback backend maps
/// to n_posix_reads / n_posix_writes.
pub type hipFilePerGpuStats_t = hipFilePerGpuStats;
/// Level 3 statistics: includes Level 2 plus per-GPU statistics
///
/// per_gpu_stats is indexed by GPU ordinal, not packed: entry i holds the
/// stats for GPU i, and slots for inactive GPUs are zero-filled. num_gpus
/// is the count of active GPUs, not the largest populated index. Consumers must
/// iterate all `HIPFILE_MAX_GPUS` slots rather than 0..num_gpus-1.
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone)]
pub struct hipFileStatsLevel3 {
    ///!< Level 2 statistics
    pub detailed: hipFileStatsLevel2_t,
    ///!< Count of active GPUs
    pub num_gpus: u32,
    ///!< Per-GPU statistics, indexed by GPU ordinal
    pub per_gpu_stats: [hipFilePerGpuStats_t; 16usize],
}
/// Level 3 statistics: includes Level 2 plus per-GPU statistics
///
/// per_gpu_stats is indexed by GPU ordinal, not packed: entry i holds the
/// stats for GPU i, and slots for inactive GPUs are zero-filled. num_gpus
/// is the count of active GPUs, not the largest populated index. Consumers must
/// iterate all `HIPFILE_MAX_GPUS` slots rather than 0..num_gpus-1.
pub type hipFileStatsLevel3_t = hipFileStatsLevel3;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
#[repr(C)]
#[cfg_attr(feature = "stable_auto", derive(stable_auto::Auto))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
