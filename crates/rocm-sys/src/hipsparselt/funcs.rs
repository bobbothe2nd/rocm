use super::types::*;
use crate::hip::*;
use rocm_include::ctype::*;

rocm_include::link! {
    hipsparselt : "hipsparselt";
    dev hipsparselt_ _exists pastey::paste;
}
