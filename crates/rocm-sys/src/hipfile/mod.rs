#[cfg(rocm_ver_since = "7.14")]
mod funcs;

#[cfg(rocm_ver_since = "7.14")]
pub use funcs::*;

#[cfg(rocm_ver_since = "7.14")]
mod types;

#[cfg(rocm_ver_since = "7.14")]
pub use types::*;
