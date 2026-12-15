use libc::{c_char, c_int, c_void};

use crate::api::V1;

use super::ZygiskNextRaw;

#[repr(C)]
pub struct ApiTable {
    pub(crate) plt_hook_fn: unsafe extern "C" fn(
        base_addr: *mut c_void,
        symbol: *const c_char,
        hook_handler: *mut c_void,
        original: *mut *mut c_void,
    ) -> c_int,
    pub(crate) inline_hook_fn: unsafe extern "C" fn(
        target: *mut c_void,
        addr: *mut c_void,
        original: *mut *mut c_void,
    ) -> c_int,
    pub(crate) inline_unhook_fn: unsafe extern "C" fn(target: *mut c_void) -> c_int,
}

impl ZygiskNextRaw for V1 {
    const API_VERSION: c_int = 1;
    type ApiTable = ApiTable;
}
