use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rocrand : "rocrand";
    dev rocrand_ _exists pastey::paste;
}
