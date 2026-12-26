//! Compile-only checks for individual native call domains.
use creusot_std::prelude::*;

#[cfg(feature = "call-domains")]
use {
    creusot_std::std::ptr::PointerExt,
    windows::Win32::{
        Globalization::{UErrorCode, u_init},
        Graphics::{
            Direct3D11::{D3D11_DEVICE_CONTEXT_TYPE, ID3D11DeviceContext},
            OpenGL::{GL_FALSE, glIsTexture},
        },
    },
};

/// Caller provides a live, initialized error cell for ICU.
#[cfg(feature = "call-domains")]
#[requires(!status.is_null_logic())]
#[requires(status.addr_logic()@ % 4 == 0)]
#[requires(status.addr_logic()@ + 4 <= usize::MAX@ + 1)]
pub unsafe fn init_icu(status: *mut UErrorCode) {
    unsafe { u_init(status) }
}

/// Requires a current OpenGL context outside primitive assembly.
#[cfg(feature = "call-domains")]
#[ensures(result@ == GL_FALSE@)]
pub unsafe fn zero_texture() -> u8 {
    unsafe { glIsTexture(0) }
}

#[cfg(feature = "call-domains")]
#[ensures(result.0@ == 0 || result.0@ == 1)]
pub unsafe fn context_kind(context: &ID3D11DeviceContext) -> D3D11_DEVICE_CONTEXT_TYPE {
    unsafe { context.GetType() }
}

#[cfg(feature = "call-domains")]
#[requires(slot@ < 14)]
pub unsafe fn empty_binding(context: &ID3D11DeviceContext, slot: u32) {
    unsafe { context.VSSetConstantBuffers(slot, None) }
}

/// Requires a supported NDIS driver environment.
#[cfg(feature = "driver-domains")]
#[ensures(result@ <= 100)]
pub unsafe fn cpu_usage() -> u32 {
    unsafe { windows::Wdk::NetworkManagement::Ndis::NdisGetCurrentProcessorCpuUsage() }
}
