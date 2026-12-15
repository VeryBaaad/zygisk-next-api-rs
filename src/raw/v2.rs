use libc::{c_char, c_int, c_void};

use crate::api::V2;

use super::{SymbolResolver, ZygiskNextRaw};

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
    pub(crate) new_symbol_resolver_fn:
        unsafe extern "C" fn(path: *const c_char, base_addr: *mut c_void) -> *mut SymbolResolver,
    pub(crate) free_symbol_resolver_fn: unsafe extern "C" fn(resolver: *mut SymbolResolver),
    pub(crate) get_base_address_fn:
        unsafe extern "C" fn(resolver: *mut SymbolResolver) -> *mut c_void,
    pub(crate) symbol_lookup_fn: unsafe extern "C" fn(
        resolver: *mut SymbolResolver,
        name: *const c_char,
        prefix: bool,
        size: *mut usize,
    ) -> *mut c_void,
    pub(crate) for_each_symbols_fn: unsafe extern "C" fn(
        resolver: *mut SymbolResolver,
        callback: unsafe extern "C" fn(
            name: *const c_char,
            addr: *mut c_void,
            size: usize,
            data: *mut c_void,
        ) -> bool,
        data: *mut c_void,
    ),
}

impl ZygiskNextRaw for V2 {
    const API_VERSION: c_int = 2;
    type ApiTable = ApiTable;
}
