# `rocm-sys`

Pure-Rust FFI bindings to C for ROCm, explicitly checks for correct ROCm versions and function calls are guaranteed to be safe provided their prerequisites defined by AMD's documentation.

## Disclaimer

This project is not affiliated with, endorsed by, or sponsored by Advanced Micro Devices, Inc. (AMD).

ROCm and AMD are trademarks of Advanced Micro Devices, Inc.

## Breaking Changes

This crate doesn't consider correcting a function's version requirement a breaking change because it has no effect on the validity of code. Any statically-linked code that compiles for a given target will still compile, but the code will support a wider range of targets. Any dynamically-loaded code that doesn't panic is now less likely to panic on older machines.

This does, however, mean you can't rely on panicking or compile errors for detecting undefined symbols.

## Implementation

Currently implemented:

- HIP - Heterogeneous-Compute Interface for Portability
- HIPRTC - HIP runtime compiler without dependencies
- hipBLAS - portable Basic Linear Algebra Subprograms
- hipBLASLt - generic and specialized GEMM kernels in HIP
- hipFFT - portable Fast Fourier Transform 
- rocBLAS - Basic Linear Algebra Subprograms for AMD-only
- rocFFT - Fast Fourier Transform for AMD-only
- MIOpen - Deep learning primitives

All `roc*` libraries are AMD-only while `hip*`/`HIP*` are portable to Nvidia if ROCm is installed.

## Usage

This is a very unsafe and low-level API. For a safer API, use `roc`.

```rust
if !rocm_sys::is_amdhip64_present() {
    return;
}

let mut count = -1;

unsafe {
    rocm_sys::hip::hipGetDeviceCount(&raw mut count);
}

println!("device count = {count}");
```

* This will output `device count = -1` or `device count = 0` on failure or `device count = N` where `N >= 1` on success
* All `hip*` functions return a `hipError_t`

## Dynamic Loading vs Static Linking

The API is the same regardless of whether you use dynamic loading or static linking, but the functionality is different. If building for a generic target, use dynamic loading. If running on the build machine, static linking is faster.

|                          | Dynamic | Static |
|--------------------------|---------|--------|
| Runtime Checks           | Y       | N      |
| Portable Across Hardware | Y       | N      |
| Compile-Time Linking     | N       | Y      |

To enable dynamic loading, enable the cargo feature `dynamic-loading`. It has no effect on the API.

When using static linking, all ROCm functions are just FFI functions with some compile-time ROCm version checks when applicable.

### Linker Errors

When using static linking, a linker error may occur when a function is linked which is not available in the installed ROCm version. Most likely, this is a result of a function being removed in a recent ROCm release or an incorrect feature check.

## Assumptions

This crate tries to assume as little about the target as possible.

- If `dynamic-loading` feature is disabled, the target is assumed to be the build machine
- `hipGetDeviceProperties` and `hipChooseDevice` are only correct where `hipDeviceProp_tR0600` == `hipDeviceProp_t` (!`hipDeviceProp_tR0000`)

These should always be true.

## Similar Crates

### `rocmrc`

By far the closest crate, providing similar ROCm bindings and safe abstraction. A superset of this crate, combining it with `roc` could recreate this functionality.

## Maintenance

All functions are hand-written (albeit using a macro) and types are auto-generated using bindgen.

Functions must be hand-written because they have version checks which bindgen doesnt make automatically. The API is as close to the C API as possible (template functions make this hard) but with a complete FFI-safe function for all implemented functions.
