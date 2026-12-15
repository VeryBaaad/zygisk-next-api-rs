use libc::{c_char, c_int};

pub const API_VERSION: c_int = 1;

#[repr(C)]
pub struct AppSpecializeArgs {
    pub(crate) process_name: *const c_char,
    pub(crate) package_name: *const c_char,
    pub(crate) se_info: *const c_char,
}

#[repr(C)]
pub struct Module {
    target_api_version: c_int,
    on_app_specialized_fn: extern "C" fn(*const AppSpecializeArgs),
}

impl Module {
    #[doc(hidden)]
    #[inline(always)]
    pub const fn new(
        target_api_version: c_int,
        on_app_specialized_fn: extern "C" fn(*const AppSpecializeArgs),
    ) -> Self {
        Self {
            target_api_version,
            on_app_specialized_fn,
        }
    }
}
