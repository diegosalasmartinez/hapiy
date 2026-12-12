use std::collections::BTreeMap;

use serde::Serialize;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    AudioSessionStateExpired, DEVICE_STATE_ACTIVE, EDataFlow, IAudioSessionControl2,
    IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eConsole,
    eRender,
};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, STGM_READ};
use windows::core::Interface;

use crate::com::{ComGuard, take_pwstr};
use crate::error::{Result, blocking};
use crate::processes::{self, ProcessTable};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevice {
    id: String,
    name: String,
    is_default: bool,
}

#[derive(Serialize)]
pub struct AudioDevices {
    outputs: Vec<AudioDevice>,
    inputs: Vec<AudioDevice>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioApp {
    pid: u32,
    name: String,
    executable: String,
}

fn device_enumerator() -> Result<IMMDeviceEnumerator> {
    Ok(unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?)
}

fn active_devices(enumerator: &IMMDeviceEnumerator, flow: EDataFlow) -> Result<Vec<IMMDevice>> {
    let collection = unsafe { enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) }?;
    let count = unsafe { collection.GetCount() }?;
    (0..count)
        .map(|index| Ok(unsafe { collection.Item(index) }?))
        .collect()
}

fn device_id(device: &IMMDevice) -> Result<String> {
    Ok(take_pwstr(unsafe { device.GetId() }?))
}

fn friendly_name(device: &IMMDevice) -> Result<String> {
    let store = unsafe { device.OpenPropertyStore(STGM_READ) }?;
    let mut value = unsafe { store.GetValue(&PKEY_Device_FriendlyName) }?;
    let name = unsafe { PropVariantToStringAlloc(&value) }.map(take_pwstr);
    unsafe { PropVariantClear(&mut value) }?;
    Ok(name?)
}

fn describe_endpoints(enumerator: &IMMDeviceEnumerator, flow: EDataFlow) -> Result<Vec<AudioDevice>> {
    let default_id = unsafe { enumerator.GetDefaultAudioEndpoint(flow, eConsole) }
        .ok()
        .and_then(|device| device_id(&device).ok());

    let mut devices = active_devices(enumerator, flow)?
        .iter()
        .map(|device| {
            let id = device_id(device)?;
            Ok(AudioDevice {
                is_default: default_id.as_deref() == Some(id.as_str()),
                name: friendly_name(device)?,
                id,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    devices.sort_by_key(|device| !device.is_default);
    Ok(devices)
}

#[tauri::command]
pub async fn list_audio_devices() -> Result<AudioDevices> {
    blocking(|| {
        let _com = ComGuard::new();
        let enumerator = device_enumerator()?;
        Ok(AudioDevices {
            outputs: describe_endpoints(&enumerator, eRender)?,
            inputs: describe_endpoints(&enumerator, eCapture)?,
        })
    })
    .await
}

fn session_pids(device: &IMMDevice) -> Result<Vec<u32>> {
    let manager: IAudioSessionManager2 = unsafe { device.Activate(CLSCTX_ALL, None) }?;
    let sessions = unsafe { manager.GetSessionEnumerator() }?;
    let count = unsafe { sessions.GetCount() }?;

    let mut pids = Vec::new();
    for index in 0..count {
        let session: IAudioSessionControl2 = unsafe { sessions.GetSession(index) }?.cast()?;
        if unsafe { session.IsSystemSoundsSession() }.0 == 0 {
            continue;
        }
        if unsafe { session.GetState() }? == AudioSessionStateExpired {
            continue;
        }
        let pid = unsafe { session.GetProcessId() }?;
        if pid != 0 {
            pids.push(pid);
        }
    }
    Ok(pids)
}

/// Lists apps that hold an audio session on any output device, one entry per app.
#[tauri::command]
pub async fn list_audio_apps() -> Result<Vec<AudioApp>> {
    blocking(|| {
        let _com = ComGuard::new();
        let enumerator = device_enumerator()?;
        let processes = ProcessTable::snapshot()?;
        let own_pid = std::process::id();
        // Another copy of Hapiy, such as the installed one next to a development build, is
        // never something to record.
        let own_name = std::env::current_exe().ok().and_then(|path| file_name(&path.to_string_lossy()));

        let mut apps = BTreeMap::new();
        for device in active_devices(&enumerator, eRender)? {
            for pid in session_pids(&device)? {
                let Some(executable) = processes::image_path(pid) else {
                    continue;
                };
                let root = processes.app_root(pid, &executable);
                if root == own_pid || (own_name.is_some() && file_name(&executable) == own_name) {
                    continue;
                }
                apps.entry(executable.to_lowercase()).or_insert_with(|| AudioApp {
                    pid: root,
                    name: processes::display_name(&executable),
                    executable,
                });
            }
        }

        let mut apps: Vec<_> = apps.into_values().collect();
        apps.sort_by_cached_key(|app| app.name.to_lowercase());
        Ok(apps)
    })
    .await
}

fn file_name(path: &str) -> Option<String> {
    std::path::Path::new(path).file_name().map(|name| name.to_string_lossy().to_lowercase())
}
