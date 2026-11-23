use std::ptr::null_mut;
use std::sync::OnceLock;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::MAX_PATH;
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO,
};
use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};

pub use crate::prelude::base_addresses::Version;

static VERSION: OnceLock<Version> = OnceLock::new();

/// File version of the process' executable, as `(major, minor, patch)`.
pub fn exe_file_version() -> Option<(u32, u32, u32)> {
    let mut file_path = vec![0u16; MAX_PATH as usize];
    unsafe {
        GetModuleFileNameW(Some(GetModuleHandleW(None).ok()?.into()), &mut file_path);
        let mut size = GetFileVersionInfoSizeW(PCWSTR(file_path.as_ptr()), None);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        GetFileVersionInfoW(PCWSTR(file_path.as_ptr()), None, size, buf.as_mut_ptr() as _).ok()?;
        let mut info: *mut VS_FIXEDFILEINFO = null_mut();
        let _ = VerQueryValueW(
            buf.as_ptr() as _,
            w!("\\\\\0"),
            &mut info as *mut *mut _ as _,
            &mut size,
        );
        let info = info.as_ref()?;
        Some((
            (info.dwFileVersionMS >> 16) & 0xffff,
            info.dwFileVersionMS & 0xffff,
            (info.dwFileVersionLS >> 16) & 0xffff,
        ))
    }
}

/// Ensures that the VERSION static gets filled, or returns the unsupported
/// version. The caller MUST exit cleanly in case of an error.
pub fn check_version() -> Result<Version, (u32, u32, u32)> {
    if let Some(v) = VERSION.get().copied() {
        return Ok(v);
    }
    let found = exe_file_version().unwrap_or((0, 0, 0));
    match Version::try_from(found) {
        Ok(v) => Ok(*VERSION.get_or_init(|| v)),
        Err(_) => Err(found),
    }
}

pub fn get_version() -> Version {
    VERSION.get().copied().expect("Game version not found")
}
