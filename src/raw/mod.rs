use core::{ffi::c_void, marker::PhantomData};

use libc::c_int;

use crate::impl_sealing::Sealed;

pub mod hyos;
pub mod v1;
pub mod v2;
pub mod v3;
pub mod v4;

pub const ZN_SUCCESS: c_int = 0;
pub const ZN_FAILED: c_int = 1;

/// An opaque symbol resolver owned by Zygisk Next.
#[repr(C)]
pub struct SymbolResolver {
    _private: [u8; 0],
}

pub trait ZygiskNextRaw: Sealed + 'static {
    const API_VERSION: c_int;

    type ApiTable: 'static;
}

pub trait ZygiskNextCompanionApi: ZygiskNextRaw {}

#[repr(transparent)]
pub struct ApiTableRef<'a, Version>
where
    Version: ZygiskNextRaw + 'a,
{
    pub(crate) api_table: *const Version::ApiTable,
    _marker: PhantomData<&'a Version>,
}

impl<'a, Version> Clone for ApiTableRef<'a, Version>
where
    Version: ZygiskNextRaw + 'a,
{
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, Version> Copy for ApiTableRef<'a, Version> where Version: ZygiskNextRaw + 'a {}

impl<'a, Version> ApiTableRef<'a, Version>
where
    Version: ZygiskNextRaw + 'a,
{
    #[doc(hidden)]
    #[inline(always)]
    pub const unsafe fn from_raw(api_table: *const Version::ApiTable) -> Self {
        Self {
            api_table,
            _marker: PhantomData,
        }
    }
}

#[repr(C)]
pub struct Module<Version>
where
    Version: ZygiskNextRaw,
{
    target_api_version: c_int,
    on_module_loaded_fn: extern "C" fn(*mut c_void, *const Version::ApiTable),
}

impl<Version> Module<Version>
where
    Version: ZygiskNextRaw,
{
    #[doc(hidden)]
    #[inline(always)]
    pub const fn new(
        on_module_loaded_fn: extern "C" fn(*mut c_void, *const Version::ApiTable),
    ) -> Self {
        Self {
            target_api_version: Version::API_VERSION,
            on_module_loaded_fn,
        }
    }
}
