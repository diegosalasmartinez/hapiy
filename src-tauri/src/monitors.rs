use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, imageops};
use serde::Serialize;
use xcap::Monitor;

use crate::error::{Error, Result, blocking};

const PREVIEW_QUALITY: u8 = 70;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    id: u32,
    name: String,
    width: u32,
    height: u32,
    refresh_rate: u32,
    is_primary: bool,
}

fn describe(monitor: &Monitor) -> Result<MonitorInfo> {
    let name = monitor
        .friendly_name()
        .ok()
        .filter(|name| !name.trim().is_empty())
        .map_or_else(|| monitor.name(), Ok)?;

    Ok(MonitorInfo {
        id: monitor.id()?,
        name,
        width: monitor.width()?,
        height: monitor.height()?,
        refresh_rate: monitor.frequency()?.round() as u32,
        is_primary: monitor.is_primary()?,
    })
}

fn find(id: u32) -> Result<Monitor> {
    Monitor::all()?
        .into_iter()
        .find(|monitor| monitor.id().is_ok_and(|candidate| candidate == id))
        .ok_or(Error::MonitorNotFound(id))
}

#[tauri::command]
pub async fn list_monitors() -> Result<Vec<MonitorInfo>> {
    blocking(|| {
        let mut monitors = Monitor::all()?
            .iter()
            .map(describe)
            .collect::<Result<Vec<_>>>()?;
        monitors.sort_by_key(|monitor| !monitor.is_primary);
        Ok(monitors)
    })
    .await
}

#[tauri::command]
pub async fn monitor_preview(id: u32, max_width: u32) -> Result<String> {
    blocking(move || {
        let frame = find(id)?.capture_image()?;
        let width = max_width.clamp(1, frame.width());
        let height = (u64::from(frame.height()) * u64::from(width) / u64::from(frame.width())) as u32;
        let scaled = DynamicImage::ImageRgba8(imageops::thumbnail(&frame, width, height.max(1))).to_rgb8();

        let mut jpeg = Vec::new();
        scaled.write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, PREVIEW_QUALITY))?;
        Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(jpeg)))
    })
    .await
}
