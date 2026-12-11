use super::types::*;
use rocm_include::ctype::*;

rocm_include::link! {
    rccl : "rccl" : rocm_ver;
    dev rccl_ _exists pastey::paste;
}
