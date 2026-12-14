#[cfg(rocm_ver_since = "7.2")]
mod funcs;

#[cfg(rocm_ver_since = "7.2")]
pub use funcs::*;

#[cfg(rocm_ver_since = "7.2")]
mod types;

#[cfg(rocm_ver_since = "7.2")]
pub use types::*;
