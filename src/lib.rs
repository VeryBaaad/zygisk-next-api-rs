#![warn(clippy::std_instead_of_core)]
#![no_std]
extern crate std;

use api::ZygiskNextApi;

pub mod api;
mod aux;
pub use aux::*;
pub mod error;
pub mod raw;

#[doc(hidden)]
pub mod utils;
pub(crate) mod impl_sealing {
    pub trait Sealed {}
}

/// A module that is loaded into a target process.
#[allow(unused_variables)]
pub trait ZygiskNextModule {
    /// The API version that this module is built against.
    type Api: raw::ZygiskNextRaw;

    /// This method gets called as soon as the module gets loaded into the target
    /// process, after all needed libraries of the main executable are loaded and
    /// before the entry (i.e. `main`) of the main executable is called.
    fn on_load(&self, api: ZygiskNextApi<'_, Self::Api>) {}
}

/// A companion process that is started by Zygisk Next for a module.
#[allow(unused_variables)]
pub trait ZygiskNextCompanion {
    /// The API version that this companion is built against.
    type Api: raw::ZygiskNextCompanionApi;

    /// This method gets called as soon as the companion gets loaded.
    fn on_loaded() {}

    /// This method gets called when the module calls `connectCompanion`.
    ///
    /// The stream refers to the unix socket shared with the module and is closed
    /// when this method returns.
    fn on_connected(stream: &mut std::os::unix::net::UnixStream) {}
}

/// Registers a [`ZygiskNextModule`] implementation as the module's entry point.
///
/// This macro exports a `zn_module` symbol that Zygisk Next reads to initialize
/// the module. The provided type must implement [`ZygiskNextModule`] and have a
/// [`Default`] implementation.
///
/// # Example
///
/// ```
/// #[derive(Default)]
/// struct MyModule;
///
/// impl zygisk_next_api::ZygiskNextModule for MyModule {
///     type Api = zygisk_next_api::api::V4;
/// }
///
/// zygisk_next_api::register_module!(MyModule);
/// ```
#[macro_export]
macro_rules! register_module {
    ($module:ty) => {
        const _: () = {
            type Api = <$module as $crate::ZygiskNextModule>::Api;

            #[repr(transparent)]
            struct AssertSyncUnsafeCell<T>(::core::cell::UnsafeCell<T>);

            unsafe impl<T> Sync for AssertSyncUnsafeCell<T> {}

            impl<T> AssertSyncUnsafeCell<T> {
                #[inline(always)]
                const fn new(value: T) -> Self {
                    Self(::core::cell::UnsafeCell::new(value))
                }
            }

            static INSTANCE: AssertSyncUnsafeCell<::core::mem::MaybeUninit<$module>> =
                AssertSyncUnsafeCell::new(::core::mem::MaybeUninit::uninit());

            extern "C" fn module_entry(
                self_handle: *mut $crate::libc::c_void,
                api_table: *const <Api as $crate::raw::ZygiskNextRaw>::ApiTable,
            ) {
                if ::std::panic::catch_unwind(::core::panic::AssertUnwindSafe(move || {
                    let instance = unsafe {
                        let slot = &mut *INSTANCE.0.get();
                        slot.write(<$module as ::core::default::Default>::default());
                        slot.assume_init_ref()
                    };

                    let api = unsafe {
                        $crate::api::ZygiskNextApi::<Api>::from_raw(self_handle, api_table)
                    };

                    <$module as $crate::ZygiskNextModule>::on_load(instance, api);
                }))
                .is_err()
                {
                    ::std::process::abort();
                }
            }

            #[unsafe(export_name = "zn_module")]
            #[used]
            static ZN_MODULE: $crate::raw::Module<Api> = $crate::raw::Module::new(module_entry);
        };
    };
}

/// Registers a [`ZygiskNextCompanion`] implementation as the companion entry
/// point.
///
/// This macro exports a `zn_companion_module` symbol that Zygisk Next reads to
/// initialize the companion. The provided type must implement
/// [`ZygiskNextCompanion`].
///
/// # Example
///
/// ```
/// struct MyCompanion;
///
/// impl zygisk_next_api::ZygiskNextCompanion for MyCompanion {
///     type Api = zygisk_next_api::api::V4;
/// }
///
/// zygisk_next_api::register_companion!(MyCompanion);
/// ```
#[macro_export]
macro_rules! register_companion {
    ($module:ty) => {
        const _: () = {
            type Api = <$module as $crate::ZygiskNextCompanion>::Api;

            extern "C" fn on_companion_loaded() {
                if ::std::panic::catch_unwind(::core::panic::AssertUnwindSafe(|| {
                    <$module as $crate::ZygiskNextCompanion>::on_loaded();
                }))
                .is_err()
                {
                    ::std::process::abort();
                }
            }

            extern "C" fn on_module_connected(fd: $crate::libc::c_int) {
                if ::std::panic::catch_unwind(::core::panic::AssertUnwindSafe(move || {
                    let mut stream = unsafe {
                        <::std::os::unix::net::UnixStream as ::std::os::fd::FromRawFd>::from_raw_fd(
                            fd,
                        )
                    };

                    <$module as $crate::ZygiskNextCompanion>::on_connected(&mut stream);
                }))
                .is_err()
                {
                    ::std::process::abort();
                }
            }

            #[unsafe(export_name = "zn_companion_module")]
            #[used]
            static ZN_COMPANION_MODULE: $crate::raw::v3::CompanionModule =
                $crate::raw::v3::CompanionModule::new(
                    <Api as $crate::raw::ZygiskNextRaw>::API_VERSION,
                    on_companion_loaded,
                    on_module_connected,
                );
        };
    };
}

#[cfg(test)]
mod compile_test {
    use crate::{ZygiskNextCompanion, ZygiskNextModule, api};

    #[derive(Default)]
    struct MyModule;

    impl ZygiskNextModule for MyModule {
        type Api = api::V4;

        fn on_load(&self, api: crate::api::ZygiskNextApi<'_, Self::Api>) {
            if let Some(runtime) = api.get_runtime()
                && let Some(hyos) = runtime.hyos()
            {
                let _ = hyos.register_module::<MyHyosModule>();
            }
        }
    }

    register_module!(MyModule);

    struct MyHyosModule;

    impl api::hyos::v1::HyosModule for MyHyosModule {
        fn on_app_specialized(_args: &api::hyos::v1::HyosAppSpecializeArgs<'_>) {}
    }

    struct MyCompanion;

    impl ZygiskNextCompanion for MyCompanion {
        type Api = api::V4;
    }

    register_companion!(MyCompanion);
}
