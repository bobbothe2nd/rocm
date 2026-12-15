use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rocsparse : "rocsparse";
    dev rocsparse_ _exists pastey::paste;
}
