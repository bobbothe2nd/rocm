# `roc`

Pure-Rust safe ROCm wrappers around `rocm-sys` and `rocm-include`, using `rocm-build` to find available libraries.

## Disclaimer

This project is not affiliated with, endorsed by, or sponsored by Advanced Micro Devices, Inc. (AMD).

ROCm and AMD are trademarks of Advanced Micro Devices, Inc.

## Usage

This API is very limited and only covers a small subset of HIP and hipRTC, but no higher level libraries (e.g., hipBLAS, rocFFT, rocSOLVER).

The example shown below compiles and launches a simple program (see [`examples/kernel_launch`](examples/kernel_launch.rs) for the full code):

```rust
use roc::{
    hip::device::Device,
    hiprtc::compile,
};

if !roc::aux::is_hip_present() {
    return;
}

const SRC: &str = r#"
extern "C" __global__
void vec_add(float* out, const float* a, const float* b, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) out[i] = a[i] + b[i];
}
"#;

const LEN: usize = 1024;

const A_VAL: f32 = 3.0;
const B_VAL: f32 = 2.0;

let dev = Device::current().unwrap();
let arch = dev.gfx_version().unwrap();

let func = {
    let hsaco = compile(SRC, arch).unwrap();
    let module = hsaco.load().unwrap();
    module.get_func("vec_add").unwrap()
};

// allocate slices, launch kernel, validate output
```

## Version Matrix

ROCm versions are automatically detected if `rocm-dyn` or `rocm-host`. `rocm-dyn` detects ROCm on the target (requires `dynamic-loading`) while `rocm-host` detects it on the build machine.

| Library | Support |
|---------|---------|
| HIP     | 17.7    |
| rocBLAS | 0.5.8   |

## Dynamic Loading vs Static Linking

The API is the same regardless of whether you use dynamic loading or static linking, but the functionality is different. If building for a generic target, use dynamic loading. If running on the build machine, static linking is faster.

|                          | Dynamic | Static |
|--------------------------|---------|--------|
| Runtime Checks           | Y       | N      |
| Portable Across Hardware | Y       | N      |
| Compile-Time Linking     | N       | Y      |

To enable dynamic loading, enable the cargo feature `dynamic-loading`. It has no effect on the API.

### Linker Errors

When using static linking, a linker error may occur when a function is linked which is not available in the installed ROCm version. Most likely, this is a result of a function being removed in a recent ROCm release or an incorrect feature check.
