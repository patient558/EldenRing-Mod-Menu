//! Мод-меню Elden Ring.
//!
//! Собирается как `dinput8.dll` и кладётся рядом с `eldenring.exe`: игра сама
//! загружает её при старте. Мы пробрасываем `DirectInput8Create` в системную
//! библиотеку, а в отдельном потоке открываем окно меню.

mod data;
#[cfg(not(feature = "preview"))]
mod event_flags;
#[cfg(feature = "preview")]
#[path = "event_flags_mock.rs"]
mod event_flags;
mod flight;
mod npc;
#[cfg(not(feature = "preview"))]
mod game;
#[cfg(feature = "preview")]
#[path = "game_mock.rs"]
mod game;
mod i18n;
mod settings;
mod ui;

use er_style::{icons, theme};

/// Предпросмотр окна без игры (cargo run --features preview --bin er-menu-preview).
#[cfg(feature = "preview")]
pub fn preview(dir: PathBuf) {
    ui::run(dir);
}

use std::ffi::c_void;
use std::path::PathBuf;
use std::{mem, ptr};

use libeldenring::codegen::base_addresses::BaseAddresses;
use libeldenring::version;
use once_cell::sync::Lazy;
use windows::core::{s, w, GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HMODULE, MAX_PATH};
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleW, GetProcAddress, LoadLibraryW,
};
use windows::Win32::System::Memory::{VirtualProtect, PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

/// Метка, по которой установщик узнаёт нашу DLL (и её версию) среди чужих dinput8.dll.
#[used]
static MARKER: [u8; 64] = {
    let src = concat!("ER-MOD-MENU-DLL v", env!("CARGO_PKG_VERSION"), ";").as_bytes();
    let mut out = [0u8; 64];
    let mut i = 0;
    while i < src.len() {
        out[i] = src[i];
        i += 1;
    }
    out
};

type FDirectInput8Create = unsafe extern "system" fn(
    hinst: HINSTANCE,
    dwversion: u32,
    riidltf: *const GUID,
    ppvout: *mut *mut c_void,
    punkouter: HINSTANCE,
) -> HRESULT;

/// `DirectInput8Create` из системной dinput8.dll.
static DIRECTINPUT8CREATE: Lazy<FDirectInput8Create> = Lazy::new(|| unsafe {
    let mut path = [0u16; MAX_PATH as usize];
    let count = GetSystemDirectoryW(Some(&mut path)) as usize;
    ptr::copy_nonoverlapping(w!("\\dinput8.dll").0, path[count..].as_mut_ptr(), 12);
    let dinput8 = LoadLibraryW(PCWSTR(path.as_ptr())).expect("system dinput8.dll");
    mem::transmute::<Option<unsafe extern "system" fn() -> isize>, FDirectInput8Create>(
        GetProcAddress(dinput8, s!("DirectInput8Create")),
    )
});

#[no_mangle]
unsafe extern "system" fn DirectInput8Create(
    hinst: HINSTANCE,
    dwversion: u32,
    riidltf: *const GUID,
    ppvout: *mut *mut c_void,
    punkouter: HINSTANCE,
) -> HRESULT {
    (DIRECTINPUT8CREATE)(hinst, dwversion, riidltf, ppvout, punkouter)
}

/// Папка, где лежит наша DLL (там же настройки и лог).
fn module_dir(hmodule: HINSTANCE) -> PathBuf {
    let mut buf = [0u16; MAX_PATH as usize];
    let len = unsafe { GetModuleFileNameW(Some(HMODULE(hmodule.0)), &mut buf) } as usize;
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
    path.parent().map(PathBuf::from).unwrap_or_default()
}

/// Пропуск заставок при запуске (тот же патч, что в practice tool).
unsafe fn skip_intro_logos() {
    let Ok(module) = GetModuleHandleW(None) else { return };
    let offset = BaseAddresses::from(version::get_version()).func_remove_intro_screens;
    let ptr = (module.0 as usize + offset) as *mut [u8; 2];
    let mut old = PAGE_PROTECTION_FLAGS(0);
    if *ptr == [0x74, 0x53] && VirtualProtect(ptr as _, 2, PAGE_EXECUTE_READWRITE, &mut old).is_ok()
    {
        *ptr = [0x90, 0x90];
        VirtualProtect(ptr as _, 2, old, &mut old).ok();
    }
}

#[no_mangle]
#[allow(clippy::missing_safety_doc)]
pub unsafe extern "system" fn DllMain(hmodule: HINSTANCE, reason: u32, _: *mut c_void) -> bool {
    if reason != DLL_PROCESS_ATTACH {
        return true;
    }

    let dir = module_dir(hmodule);
    let supported = version::check_version();
    if supported.is_ok() && settings::Settings::load(&dir).skip_intro {
        skip_intro_logos();
    }

    std::thread::spawn(move || {
        Lazy::force(&DIRECTINPUT8CREATE);
        settings::init_logging(&dir);
        match supported {
            Ok(v) => {
                log::info!("game version {:?}", <(u32, u32, u32)>::from(v));
                ui::run(dir);
            },
            Err((a, b, c)) => {
                log::error!("unsupported game version {a}.{b}.{c}");
                ui::run_unsupported(dir, (a, b, c));
            },
        }
    });
    true
}
