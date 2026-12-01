//! Windows integration boundary. API bindings are configured, not initialized.
#![deny(unsafe_op_in_unsafe_fn)]

pub const fn is_windows() -> bool {
    cfg!(target_os = "windows")
}

pub const fn is_supported_target() -> bool {
    cfg!(all(target_os = "windows", target_arch = "x86_64"))
}

// Keep native types at the platform boundary; core has no Windows dependencies.
#[cfg(windows)]
pub mod native {
    pub use windows::Graphics::Capture::GraphicsCaptureSession;
    pub use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
    pub use windows::Win32::Graphics::Dxgi::IDXGIOutputDuplication;
    pub use windows::Win32::Media::Audio::IAudioClient;
    pub use windows::Win32::Media::MediaFoundation::IMFSinkWriter;
}

#[cfg(windows)]
pub mod adapters {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ERROR_NOT_FOUND, DXGI_ADAPTER_FLAG_SOFTWARE};
    #[derive(Debug)]
    pub struct Adapter { pub name: String, pub vendor_id: u32, pub device_id: u32, pub dedicated_bytes: usize, pub software: bool }
    pub fn enumerate() -> windows::core::Result<Vec<Adapter>> {
        // SAFETY: DXGI returns owned COM interfaces. No caller pointers or borrowed memory.
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
        let mut result = Vec::new();
        for index in 0..128 {
            // SAFETY: factory is live; enumeration accepts an integer index.
            let adapter = match unsafe { factory.EnumAdapters1(index) } {
                Ok(value) => value, Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => return Ok(result), Err(e) => return Err(e),
            };
            // SAFETY: live adapter; wrapper returns the description by value.
            let d = unsafe { adapter.GetDesc1()? };
            let len = d.Description.iter().position(|&v| v == 0).unwrap_or(d.Description.len());
            result.push(Adapter { name: String::from_utf16_lossy(&d.Description[..len]), vendor_id: d.VendorId, device_id: d.DeviceId, dedicated_bytes: d.DedicatedVideoMemory, software: d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 });
        }
        Ok(result)
    }
    pub fn wgc_supported() -> windows::core::Result<bool> { super::native::GraphicsCaptureSession::IsSupported() }
}
