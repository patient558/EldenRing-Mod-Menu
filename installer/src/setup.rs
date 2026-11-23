//! Поиск игры и операции установки/удаления мода.

use std::fs;
use std::path::{Path, PathBuf};

use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};

pub const DLL_NAME: &str = "dinput8.dll";
pub const BACKUP_NAME: &str = "dinput8.dll.bak";
const MARKER: &[u8] = b"ER-MOD-MENU-DLL v";
const STEAM_APP_ID: &str = "1245620";

/// Встроенная DLL мода (пустая, если установщик собран без неё).
pub static EMBEDDED_DLL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dinput8.dll"));

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModState {
    NotInstalled,
    /// Установлена именно эта сборка.
    Current,
    /// Установлена другая версия мода.
    OtherVersion(String),
    /// В папке лежит чужой dinput8.dll (другой мод) — при установке уйдёт в .bak.
    ForeignDll,
}

#[derive(Clone, Debug)]
pub struct GameInfo {
    pub dir: PathBuf,
    pub version: Option<(u32, u32, u32)>,
    pub state: ModState,
    pub has_backup: bool,
    pub has_steam_appid: bool,
}

impl GameInfo {
    pub fn inspect(dir: &Path) -> Option<Self> {
        let exe = dir.join("eldenring.exe");
        if !exe.is_file() {
            return None;
        }
        Some(Self {
            dir: dir.to_path_buf(),
            version: file_version(&exe),
            state: mod_state(&dir.join(DLL_NAME)),
            has_backup: dir.join(BACKUP_NAME).is_file(),
            has_steam_appid: dir.join("steam_appid.txt").is_file(),
        })
    }

    /// exe 2.7.x — патч 1.17, под который собрано меню.
    pub fn supported(&self) -> bool {
        matches!(self.version, Some((2, 7, _)))
    }
}

pub fn embedded_version() -> Option<String> {
    marker_version(EMBEDDED_DLL)
}

fn marker_version(bytes: &[u8]) -> Option<String> {
    let pos = bytes.windows(MARKER.len()).position(|w| w == MARKER)?;
    let rest = &bytes[pos + MARKER.len()..];
    let end = rest.iter().position(|&b| b == b';')?;
    Some(String::from_utf8_lossy(&rest[..end]).into_owned())
}

fn mod_state(dll: &Path) -> ModState {
    let Ok(bytes) = fs::read(dll) else { return ModState::NotInstalled };
    if !EMBEDDED_DLL.is_empty() && bytes == EMBEDDED_DLL {
        return ModState::Current;
    }
    match marker_version(&bytes) {
        Some(v) => ModState::OtherVersion(v),
        None => ModState::ForeignDll,
    }
}

pub fn install(info: &GameInfo, steam_appid: bool) -> Result<(), String> {
    if EMBEDDED_DLL.is_empty() {
        return Err("installer was built without the mod DLL".into());
    }
    let dll = info.dir.join(DLL_NAME);
    if info.state == ModState::ForeignDll {
        let backup = info.dir.join(BACKUP_NAME);
        if backup.exists() {
            return Err(format!("{BACKUP_NAME} already exists"));
        }
        fs::rename(&dll, &backup).map_err(|e| e.to_string())?;
    }
    fs::write(&dll, EMBEDDED_DLL).map_err(|e| e.to_string())?;
    if steam_appid && !info.has_steam_appid {
        fs::write(info.dir.join("steam_appid.txt"), STEAM_APP_ID).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn uninstall(info: &GameInfo) -> Result<(), String> {
    let dll = info.dir.join(DLL_NAME);
    if matches!(info.state, ModState::Current | ModState::OtherVersion(_)) {
        fs::remove_file(&dll).map_err(|e| e.to_string())?;
    }
    let backup = info.dir.join(BACKUP_NAME);
    if backup.is_file() && !dll.exists() {
        fs::rename(&backup, &dll).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Запуск eldenring.exe напрямую — без лаунчера EasyAntiCheat.
pub fn launch(info: &GameInfo) -> Result<(), String> {
    std::process::Command::new(info.dir.join("eldenring.exe"))
        .current_dir(&info.dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

// Поиск игры

/// Папки, где обычно лежит игра: библиотеки Steam и популярные пути.
pub fn find_game() -> Option<PathBuf> {
    candidates().into_iter().find(|d| d.join("eldenring.exe").is_file())
}

fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for lib in steam_libraries() {
        out.push(lib.join("steamapps/common/ELDEN RING/Game"));
    }
    for drive in 'C'..='Z' {
        let root = PathBuf::from(format!("{drive}:\\"));
        if !root.exists() {
            continue;
        }
        for rel in [
            "Games\\ELDEN RING\\Game",
            "Games\\Elden Ring\\Game",
            "Program Files (x86)\\Steam\\steamapps\\common\\ELDEN RING\\Game",
            "SteamLibrary\\steamapps\\common\\ELDEN RING\\Game",
            "Steam\\steamapps\\common\\ELDEN RING\\Game",
            "ELDEN RING\\Game",
        ] {
            out.push(root.join(rel));
        }
    }
    out
}

fn steam_libraries() -> Vec<PathBuf> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam") else {
        return Vec::new();
    };
    let Ok(steam) = key.get_value::<String, _>("SteamPath") else { return Vec::new() };
    let steam = PathBuf::from(steam);
    let mut libs = vec![steam.clone()];
    if let Ok(vdf) = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
        // Строки вида:  "path"		"D:\\SteamLibrary"
        for line in vdf.lines() {
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 4 && parts[1] == "path" {
                libs.push(PathBuf::from(parts[3].replace("\\\\", "\\")));
            }
        }
    }
    libs
}

fn file_version(path: &Path) -> Option<(u32, u32, u32)> {
    let wide: Vec<u16> = path.as_os_str().encode_wide_null();
    unsafe {
        let mut size = GetFileVersionInfoSizeW(PCWSTR(wide.as_ptr()), None);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        GetFileVersionInfoW(PCWSTR(wide.as_ptr()), None, size, buf.as_mut_ptr() as _).ok()?;
        let mut info: *mut VS_FIXEDFILEINFO = std::ptr::null_mut();
        let _ = VerQueryValueW(
            buf.as_ptr() as _,
            windows::core::w!("\\"),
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

trait EncodeWideNull {
    fn encode_wide_null(&self) -> Vec<u16>;
}

impl EncodeWideNull for std::ffi::OsStr {
    fn encode_wide_null(&self) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        self.encode_wide().chain(std::iter::once(0)).collect()
    }
}
