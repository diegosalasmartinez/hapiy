use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED,
};
use windows::core::PWSTR;

pub struct ComGuard {
    owns_init: bool,
}

impl ComGuard {
    pub fn new() -> Self {
        // A thread already initialized as STA reports RPC_E_CHANGED_MODE; COM is still usable there.
        let owns_init = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        Self { owns_init }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.owns_init {
            unsafe { CoUninitialize() };
        }
    }
}

pub fn take_pwstr(value: PWSTR) -> String {
    if value.is_null() {
        return String::new();
    }
    let text = unsafe { value.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(value.0 as _)) };
    text
}
