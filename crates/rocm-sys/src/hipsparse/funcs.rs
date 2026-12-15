use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hipsparse : "hipsparse";
    dev hipsparse_ _exists pastey::paste;
}
