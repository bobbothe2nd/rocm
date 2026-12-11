use super::types::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hipfile : "hipfile" : rocm_ver;
    dev hipfile_ _exists pastey::paste;
}
