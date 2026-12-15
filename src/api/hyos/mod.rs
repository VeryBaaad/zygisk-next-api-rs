use core::marker::PhantomData;

use crate::raw;

pub mod v1;
pub use v1::V1;

#[repr(transparent)]
pub struct HyosApi<'a, Version> {
    pub(crate) runtime: &'a raw::v4::Runtime,
    _marker: PhantomData<Version>,
}

impl<'a, Version> HyosApi<'a, Version> {
    #[inline(always)]
    pub(crate) const fn new(runtime: &'a raw::v4::Runtime) -> Self {
        Self {
            runtime,
            _marker: PhantomData,
        }
    }
}
