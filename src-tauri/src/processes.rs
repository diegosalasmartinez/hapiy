use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{HSTRING, PWSTR};

use crate::error::Result;

const MAX_ANCESTRY_DEPTH: usize = 32;

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub struct ProcessTable {
    parents: HashMap<u32, u32>,
}

impl ProcessTable {
    pub fn snapshot() -> Result<Self> {
        let snapshot = OwnedHandle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }?);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut parents = HashMap::new();
        let mut next = unsafe { Process32FirstW(snapshot.0, &mut entry) };
        while next.is_ok() {
            parents.insert(entry.th32ProcessID, entry.th32ParentProcessID);
            next = unsafe { Process32NextW(snapshot.0, &mut entry) };
        }
        Ok(Self { parents })
    }

    /// Browsers and Electron apps play audio from a helper process. Process loopback captures a
    /// whole process tree, so the user-facing app is the topmost ancestor running the same executable.
    pub fn app_root(&self, pid: u32, executable: &str) -> u32 {
        let mut root = pid;
        for _ in 0..MAX_ANCESTRY_DEPTH {
            match self.parents.get(&root) {
                Some(&parent) if parent != 0 && image_path(parent).as_deref() == Some(executable) => {
                    root = parent;
                }
                _ => break,
            }
        }
        root
    }
}

pub fn image_path(pid: u32) -> Option<String> {
    let process = OwnedHandle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?);
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length)
    }
    .ok()?;
    Some(String::from_utf16_lossy(&buffer[..length as usize]))
}

pub fn display_name(executable: &str) -> String {
    file_description(executable).unwrap_or_else(|| {
        Path::new(executable)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| executable.to_owned())
    })
}

fn file_description(executable: &str) -> Option<String> {
    let path = HSTRING::from(executable);
    let size = unsafe { GetFileVersionInfoSizeW(&path, None) };
    if size == 0 {
        return None;
    }
    let mut info = vec![0u8; size as usize];
    unsafe { GetFileVersionInfoW(&path, None, size, info.as_mut_ptr().cast()) }.ok()?;

    let (translation, bytes) = query_value(&info, r"\VarFileInfo\Translation")?;
    if bytes < 4 {
        return None;
    }
    let [language, codepage] = unsafe { *(translation as *const [u16; 2]) };

    let key = format!(r"\StringFileInfo\{language:04x}{codepage:04x}\FileDescription");
    let (text, units) = query_value(&info, &key)?;
    let text = unsafe { std::slice::from_raw_parts(text as *const u16, units as usize) };
    let description = String::from_utf16_lossy(text);
    let description = description.trim_end_matches('\0').trim();
    (!description.is_empty()).then(|| description.to_owned())
}

fn query_value(info: &[u8], key: &str) -> Option<(*const c_void, u32)> {
    let mut value = std::ptr::null_mut();
    let mut length = 0u32;
    let found = unsafe {
        VerQueryValueW(info.as_ptr().cast(), &HSTRING::from(key), &mut value, &mut length)
    };
    (found.as_bool() && !value.is_null() && length > 0).then_some((value as *const c_void, length))
}
