use core::ffi::CStr;

use crate::{
    error::ZygiskNextError,
    impl_sealing::Sealed,
    raw::{self, ZN_SUCCESS},
};

use super::HyosApi;
use crate::api::v4::ZygiskNextRuntime;

#[derive(Clone, Copy)]
pub struct V1;

impl Sealed for V1 {}

pub struct HyosAppSpecializeArgs<'a> {
    pub process_name: &'a CStr,
    pub package_name: &'a CStr,
    pub se_info: &'a CStr,
}

impl<'a> HyosAppSpecializeArgs<'a> {
    #[inline(always)]
    unsafe fn from_raw(args: &'a raw::hyos::v1::AppSpecializeArgs) -> Self {
        Self {
            process_name: unsafe { CStr::from_ptr(args.process_name) },
            package_name: unsafe { CStr::from_ptr(args.package_name) },
            se_info: unsafe { CStr::from_ptr(args.se_info) },
        }
    }
}

pub trait HyosModule {
    fn on_app_specialized(args: &HyosAppSpecializeArgs<'_>);
}

impl<'a> ZygiskNextRuntime<'a> {
    #[inline(always)]
    pub fn hyos(&self) -> Option<HyosApi<'a, V1>> {
        let runtime = self.0;

        if runtime.runtime_type != raw::v4::RuntimeType::HYOS {
            return None;
        }

        Some(HyosApi::new(runtime))
    }
}

impl HyosApi<'_, V1> {
    #[inline(always)]
    pub fn register_module<M: HyosModule>(&self) -> Result<(), ZygiskNextError> {
        extern "C" fn on_app_specialized<M: HyosModule>(
            args: *const raw::hyos::v1::AppSpecializeArgs,
        ) {
            if std::panic::catch_unwind(::core::panic::AssertUnwindSafe(|| {
                if let Some(args) = unsafe { args.as_ref() } {
                    let args = unsafe { HyosAppSpecializeArgs::from_raw(args) };
                    M::on_app_specialized(&args);
                }
            }))
            .is_err()
            {
                std::process::abort();
            }
        }

        let module =
            raw::hyos::v1::Module::new(raw::hyos::v1::API_VERSION, on_app_specialized::<M>);

        match unsafe {
            (self.runtime.register_module_fn)((&module as *const raw::hyos::v1::Module).cast())
        } {
            ZN_SUCCESS => Ok(()),
            _ => Err(ZygiskNextError::RegisterModuleError),
        }
    }
}
