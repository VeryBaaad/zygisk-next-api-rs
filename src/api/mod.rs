use libc::c_void;

use crate::raw::{ApiTableRef, ZygiskNextRaw};

pub mod v1;
pub use v1::V1;

pub mod v2;
pub use v2::V2;

pub mod v3;
pub use v3::V3;

pub mod v4;
pub use v4::V4;

pub mod hyos;

pub struct ZygiskNextApi<'a, Version>
where
    Version: ZygiskNextRaw + 'a,
{
    api_table: ApiTableRef<'a, Version>,
    self_handle: *mut c_void,
}

impl<'a, Version> ZygiskNextApi<'a, Version>
where
    Version: ZygiskNextRaw + 'a,
{
    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn from_raw(
        self_handle: *mut c_void,
        api_table: *const <Version as ZygiskNextRaw>::ApiTable,
    ) -> Self {
        Self {
            api_table: unsafe { ApiTableRef::from_raw(api_table) },
            self_handle,
        }
    }

    #[doc(hidden)]
    #[inline(always)]
    pub unsafe fn dispatch(&self) -> &<Version as ZygiskNextRaw>::ApiTable {
        unsafe { &*self.api_table.api_table }
    }

    #[doc(hidden)]
    #[inline(always)]
    pub fn self_handle(&self) -> *mut c_void {
        self.self_handle
    }
}
