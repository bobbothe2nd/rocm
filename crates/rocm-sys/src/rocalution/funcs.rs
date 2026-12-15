use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rocalution : "rocalution";
    dev rocalution_ _exists pastey::paste;
}
