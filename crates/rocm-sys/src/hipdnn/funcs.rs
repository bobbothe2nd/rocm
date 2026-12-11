use super::types::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hipdnn : "hipdnn" : rocm_ver;
    dev hipdnn_ _exists pastey::paste;
}
