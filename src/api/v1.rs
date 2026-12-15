use core::ffi::CStr;

use libc::c_void;

use crate::{error::ZygiskNextError, impl_sealing::Sealed, raw::ZN_SUCCESS, utils};

#[derive(Clone, Copy)]
pub struct V1;

impl Sealed for V1 {}

impl super::ZygiskNextApi<'_, V1> {
    /// Hook a function in the PLT (Procedure Linkage Table) of the library
    /// loaded at `base_addr`.
    ///
    /// The PLT entry for `symbol` is replaced with `hook_handler`. If `original`
    /// is [`Some`], the previous function pointer is written to it. This is a
    /// caller-oriented hook: only calls going through the PLT of the selected
    /// library are redirected. To remove the hook, call this method again with
    /// `hook_handler` set to the original function pointer.
    ///
    /// Returns [`ZygiskNextError::PltHookError`] if the hook could not be
    /// installed.
    ///
    /// # Safety
    ///
    /// `base_addr` must be the base address of a loaded library, `symbol` must
    /// name a function in that library's PLT, and the function pointers must use
    /// an ABI compatible with the hooked function. If `original` is [`Some`], it
    /// must be valid for writes for the duration of the call.
    #[inline(always)]
    pub unsafe fn plt_hook<S>(
        &mut self,
        base_addr: *mut c_void,
        symbol: S,
        hook_handler: *const (),
        original: Option<&mut *const ()>,
    ) -> Result<(), ZygiskNextError>
    where
        S: AsRef<CStr>,
    {
        // fail compilation if data and function pointer sizes don't match (not supported)
        let _: () = utils::ShapeAssertion::<*const (), extern "C" fn()>::ASSERT;

        let api_dispatch = unsafe { self.dispatch() };
        let symbol = symbol.as_ref();
        let original = original.map(|original| original as *mut *const () as *mut *mut c_void);

        match unsafe {
            (api_dispatch.plt_hook_fn)(
                base_addr,
                symbol.as_ptr(),
                hook_handler as *mut c_void,
                original.unwrap_or(core::ptr::null_mut()),
            )
        } {
            ZN_SUCCESS => Ok(()),
            _ => Err(ZygiskNextError::PltHookError),
        }
    }

    /// Hook the function at `target` with `replacement`.
    ///
    /// If `original` is [`Some`], the address of the original function is
    /// written to it. This performs a global hook in the current process. In the
    /// current implementation an address can only be hooked once, so a module
    /// cannot hook an address that is already hooked by another module unless
    /// that module has since unhooked it.
    ///
    /// Returns [`ZygiskNextError::InlineHookError`] if the hook could not be
    /// installed.
    ///
    /// # Safety
    ///
    /// `target` must be the address of a function that can be patched, and
    /// `replacement` must use an ABI compatible with the hooked function. If
    /// `original` is [`Some`], it must be valid for writes for the duration of the
    /// call.
    #[inline(always)]
    pub unsafe fn inline_hook(
        &mut self,
        target: *mut c_void,
        replacement: *const (),
        original: Option<&mut *const ()>,
    ) -> Result<(), ZygiskNextError> {
        // fail compilation if data and function pointer sizes don't match (not supported)
        let _: () = utils::ShapeAssertion::<*const (), extern "C" fn()>::ASSERT;

        let api_dispatch = unsafe { self.dispatch() };
        let original = original.map(|original| original as *mut *const () as *mut *mut c_void);

        match unsafe {
            (api_dispatch.inline_hook_fn)(
                target,
                replacement as *mut c_void,
                original.unwrap_or(core::ptr::null_mut()),
            )
        } {
            ZN_SUCCESS => Ok(()),
            _ => Err(ZygiskNextError::InlineHookError),
        }
    }

    /// Remove an inline hook previously installed at `target`.
    ///
    /// Returns [`ZygiskNextError::InlineUnhookError`] if the hook could not be
    /// removed.
    ///
    /// # Safety
    ///
    /// `target` must be an address that was previously hooked by
    /// [`Self::inline_hook`].
    #[inline(always)]
    pub unsafe fn inline_unhook(&mut self, target: *mut c_void) -> Result<(), ZygiskNextError> {
        let api_dispatch = unsafe { self.dispatch() };

        match unsafe { (api_dispatch.inline_unhook_fn)(target) } {
            ZN_SUCCESS => Ok(()),
            _ => Err(ZygiskNextError::InlineUnhookError),
        }
    }
}
