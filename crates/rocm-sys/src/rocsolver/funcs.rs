use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rocsolver : "rocsolver";
    dev rocsolver_ _exists pastey::paste;
}
