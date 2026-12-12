use tauri::{Theme, WebviewWindow};
use windows::Win32::Foundation::COLORREF;
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWINDOWATTRIBUTE,
    DwmSetWindowAttribute,
};

use crate::error::Result;

#[derive(serde::Deserialize)]
pub struct TitleBarColors {
    dark: bool,
    caption: String,
    text: String,
    border: String,
}

fn colorref(hex: &str) -> Option<COLORREF> {
    let rgb = u32::from_str_radix(hex.trim().trim_start_matches('#'), 16).ok()?;
    let (r, g, b) = ((rgb >> 16) & 0xff, (rgb >> 8) & 0xff, rgb & 0xff);
    Some(COLORREF(b << 16 | g << 8 | r))
}

fn set_color(window: &WebviewWindow, attribute: DWMWINDOWATTRIBUTE, hex: &str) -> Result<()> {
    let Some(color) = colorref(hex) else {
        return Ok(());
    };
    unsafe {
        DwmSetWindowAttribute(
            window.hwnd()?,
            attribute,
            (&raw const color).cast(),
            size_of::<COLORREF>() as u32,
        )
    }?;
    Ok(())
}

/// Paints the native title bar with the app theme so the window reads as one surface.
/// The window starts hidden and is shown here, once it no longer flashes the default colors.
#[tauri::command]
pub fn apply_window_theme(window: WebviewWindow, colors: TitleBarColors) -> Result<()> {
    window.set_theme(Some(if colors.dark { Theme::Dark } else { Theme::Light }))?;
    // Caption colors need Windows 11; Windows 10 keeps the light or dark system title bar.
    let _ = set_color(&window, DWMWA_CAPTION_COLOR, &colors.caption)
        .and_then(|()| set_color(&window, DWMWA_TEXT_COLOR, &colors.text))
        .and_then(|()| set_color(&window, DWMWA_BORDER_COLOR, &colors.border));
    if !window.is_visible()? {
        window.show()?;
        window.set_focus()?;
    }
    Ok(())
}
