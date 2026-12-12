use std::time::{Duration, Instant};

use windows::Foundation::TimeSpan;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_BOX, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::core::{Interface, factory};

use super::gpu::Gpu;
use crate::error::{Error, Result};

const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(2);

pub struct ScreenCapture {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    width: u32,
    height: u32,
    latest: Option<ID3D11Texture2D>,
}

impl ScreenCapture {
    pub fn start(gpu: &Gpu, monitor_id: u32) -> Result<Self> {
        let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let monitor = HMONITOR(monitor_id as usize as *mut _);
        let item: GraphicsCaptureItem = unsafe { interop.CreateForMonitor(monitor) }
            .map_err(|_| Error::MonitorNotFound(monitor_id))?;
        let size = item.Size()?;

        let dxgi_device = gpu.device.cast::<IDXGIDevice>()?;
        let device = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi_device) }?.cast::<IDirect3DDevice>()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            size,
        )?;
        let session = pool.CreateCaptureSession(&item)?;
        // The yellow capture border is redundant: the app already shows that it is recording.
        let _ = session.SetIsBorderRequired(false);
        let _ = session.SetIsCursorCaptureEnabled(true);
        // Displays faster than 60 Hz otherwise deliver frames at the system's default pace.
        let _ = session.SetMinUpdateInterval(TimeSpan { Duration: 10_000 });
        session.StartCapture()?;

        // H.264 needs even dimensions; the odd edge row or column is dropped.
        let mut capture = Self {
            pool,
            session,
            width: size.Width as u32 & !1,
            height: size.Height as u32 & !1,
            latest: None,
        };

        let deadline = Instant::now() + FIRST_FRAME_TIMEOUT;
        while capture.latest.is_none() {
            if Instant::now() > deadline {
                return Err(Error::MonitorNotFound(monitor_id));
            }
            std::thread::sleep(Duration::from_millis(5));
            capture.take_newest(gpu)?;
        }
        Ok(capture)
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Returns the frame to encode. When the screen has not changed since the last call,
    /// the previous frame is returned again.
    pub fn refresh(&mut self, gpu: &Gpu) -> Result<&ID3D11Texture2D> {
        self.take_newest(gpu)?;
        self.latest.as_ref().ok_or(Error::Task)
    }

    fn take_newest(&mut self, gpu: &Gpu) -> Result<()> {
        let mut newest = None;
        while let Ok(frame) = self.pool.TryGetNextFrame() {
            if let Some(previous) = newest.replace(frame) {
                let _ = previous.Close();
            }
        }

        if let Some(frame) = newest {
            let surface = frame.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?;
            let source: ID3D11Texture2D = unsafe { surface.GetInterface() }?;
            let copy = self.new_texture(gpu)?;
            let region = D3D11_BOX { left: 0, top: 0, front: 0, right: self.width, bottom: self.height, back: 1 };
            unsafe { gpu.context.CopySubresourceRegion(&copy, 0, 0, 0, 0, &source, 0, Some(&region)) };
            let _ = frame.Close();
            self.latest = Some(copy);
        }
        Ok(())
    }

    fn new_texture(&self, gpu: &Gpu) -> Result<ID3D11Texture2D> {
        let description = D3D11_TEXTURE2D_DESC {
            Width: self.width,
            Height: self.height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut texture = None;
        unsafe { gpu.device.CreateTexture2D(&description, None, Some(&mut texture)) }?;
        texture.ok_or(Error::Task)
    }
}

impl Drop for ScreenCapture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}
