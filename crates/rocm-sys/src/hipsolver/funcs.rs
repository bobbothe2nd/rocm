use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hipsolver : "hipsolver";
    dev hipsolver_ _exists pastey::paste;
}
