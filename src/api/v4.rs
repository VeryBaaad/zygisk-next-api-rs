use core::{ffi::CStr, ptr::NonNull};
use std::os::{fd::FromRawFd, unix::net::UnixStream};

use libc::{c_char, c_int, c_void};

use crate::{error::ZygiskNextError, impl_sealing::Sealed, raw::ZN_SUCCESS, utils};

pub use super::v2::SymbolResolver;
pub use crate::raw::v4::RuntimeType;
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct ZygiskNextRuntime<'a>(pub(crate) &'a crate::raw::v4::Runtime);

impl ZygiskNextRuntime<'_> {
    #[inline(always)]
    pub fn runtime_type(&self) -> RuntimeType {
        self.0.runtime_type
    }

    #[inline(always)]
    pub fn api_version(&self) -> c_int {
        self.0.api_version
    }
}

#[derive(Clone, Copy)]
pub struct V4;

impl Sealed for V4 {}

impl super::ZygiskNextApi<'_, V4> {
    /// # Safety
    ///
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

    /// # Safety
    ///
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

    /// # Safety
    ///
    #[inline(always)]
    pub unsafe fn inline_unhook(&mut self, target: *mut c_void) -> Result<(), ZygiskNextError> {
        let api_dispatch = unsafe { self.dispatch() };

        match unsafe { (api_dispatch.inline_unhook_fn)(target) } {
            ZN_SUCCESS => Ok(()),
            _ => Err(ZygiskNextError::InlineUnhookError),
        }
    }

    /// # Safety
    ///
    #[inline(always)]
    pub unsafe fn new_symbol_resolver<S>(
        &self,
        path: S,
        base_addr: Option<NonNull<c_void>>,
    ) -> Result<SymbolResolver, ZygiskNextError>
    where
        S: AsRef<CStr>,
    {
        let api_dispatch = unsafe { self.dispatch() };
        let path = path.as_ref();
        let resolver = unsafe {
            (api_dispatch.new_symbol_resolver_fn)(
                path.as_ptr(),
                base_addr.map_or(core::ptr::null_mut(), NonNull::as_ptr),
            )
        };

        let resolver = NonNull::new(resolver).ok_or(ZygiskNextError::SymbolResolverError)?;

        Ok(SymbolResolver {
            resolver,
            free_symbol_resolver_fn: api_dispatch.free_symbol_resolver_fn,
        })
    }

    #[inline(always)]
    pub fn get_base_address(&self, resolver: &SymbolResolver) -> Option<NonNull<c_void>> {
        let api_dispatch = unsafe { self.dispatch() };
        let addr = unsafe { (api_dispatch.get_base_address_fn)(resolver.resolver.as_ptr()) };

        NonNull::new(addr)
    }

    #[inline(always)]
    pub fn symbol_lookup<S>(
        &self,
        resolver: &SymbolResolver,
        name: S,
        prefix: bool,
        size: Option<&mut usize>,
    ) -> Option<NonNull<c_void>>
    where
        S: AsRef<CStr>,
    {
        let api_dispatch = unsafe { self.dispatch() };
        let name = name.as_ref();
        let size = size.map_or(core::ptr::null_mut(), |size| size as *mut usize);
        let addr = unsafe {
            (api_dispatch.symbol_lookup_fn)(resolver.resolver.as_ptr(), name.as_ptr(), prefix, size)
        };

        NonNull::new(addr)
    }

    /// # Safety
    ///
    #[inline(always)]
    pub unsafe fn for_each_symbols<F>(&self, resolver: &SymbolResolver, mut callback: F)
    where
        F: FnMut(&CStr, *mut c_void, usize) -> bool,
    {
        let api_dispatch = unsafe { self.dispatch() };
        let data = (&mut callback as *mut F).cast::<c_void>();

        unsafe {
            (api_dispatch.for_each_symbols_fn)(
                resolver.resolver.as_ptr(),
                for_each_symbols_callback::<F>,
                data,
            )
        };
    }

    #[inline(always)]
    pub fn with_companion<R>(
        &mut self,
        f: impl FnOnce(&mut UnixStream) -> R,
    ) -> Result<R, ZygiskNextError> {
        let api_dispatch = unsafe { self.dispatch() };

        match unsafe { (api_dispatch.connect_companion_fn)(self.self_handle()) } {
            -1 => Err(ZygiskNextError::ConnectCompanionError),
            fd => {
                let mut companion_sock = unsafe { UnixStream::from_raw_fd(fd) };
                Ok(f(&mut companion_sock))
            }
        }
    }

    #[inline(always)]
    pub fn get_runtime(&self) -> Option<ZygiskNextRuntime<'_>> {
        let runtime = unsafe { (self.dispatch().get_runtime_fn)() };
        let runtime = unsafe { runtime.as_ref() }?;

        Some(ZygiskNextRuntime(runtime))
    }
}

unsafe extern "C" fn for_each_symbols_callback<F>(
    name: *const c_char,
    addr: *mut c_void,
    size: usize,
    data: *mut c_void,
) -> bool
where
    F: FnMut(&CStr, *mut c_void, usize) -> bool,
{
    let callback = unsafe { &mut *data.cast::<F>() };
    let name = unsafe { CStr::from_ptr(name) };

    callback(name, addr, size)
}
