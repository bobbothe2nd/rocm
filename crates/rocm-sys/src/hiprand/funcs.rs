use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hiprand : "hiprand";
    dev hiprand_ _exists pastey::paste;
}
