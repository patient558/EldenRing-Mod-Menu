//! Резервная копия сохранений Elden Ring на рабочий стол.
//!
//! Формат папки `EldenRing_save_backup_ГГГГ-ММ-ДД_ЧЧ-ММ`:
//! - `AppData_Roaming_EldenRing` — копия %APPDATA%\EldenRing (сейвы ER0000.sl2 и настройки графики);
//! - `RUNE_1245620` — данные эмулятора Steam, если он есть;
//! - `КАК_ВОССТАНОВИТЬ.txt` — инструкция.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath, KNOWN_FOLDER_FLAG};

/// Где эмулятор RUNE хранит данные игры (есть только у такой сборки).
const RUNE_DIR: &str = r"C:\Users\Public\Documents\Steam\RUNE\1245620";

#[derive(Debug)]
pub struct Backup {
    pub dir: PathBuf,
    pub files: usize,
    pub bytes: u64,
}

/// Папка «Рабочий стол» текущего пользователя (учитывает перенос в OneDrive и т.п.).
pub fn desktop_dir() -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Desktop, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let path = p.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(p.0 as _));
        path
    }
}

/// Папка с сохранениями игры: %APPDATA%\EldenRing.
pub fn saves_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("EldenRing")).filter(|p| p.is_dir())
}

fn timestamp() -> String {
    let t = unsafe { GetLocalTime() };
    format!("{:04}-{:02}-{:02}_{:02}-{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute)
}

/// Создаёт резервную копию на рабочем столе. Копии проверяются по размеру файлов.
pub fn create() -> io::Result<Backup> {
    let saves = saves_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "%APPDATA%\\EldenRing not found"))?;
    let desktop =
        desktop_dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Desktop folder not found"))?;

    let stamp = timestamp();
    let mut dir = desktop.join(format!("EldenRing_save_backup_{stamp}"));
    let mut n = 2;
    while dir.exists() {
        dir = desktop.join(format!("EldenRing_save_backup_{stamp}_{n}"));
        n += 1;
    }
    fs::create_dir_all(&dir)?;

    let mut backup = Backup { dir: dir.clone(), files: 0, bytes: 0 };
    copy_dir(&saves, &dir.join("AppData_Roaming_EldenRing"), &mut backup)?;
    let rune = Path::new(RUNE_DIR);
    if rune.is_dir() {
        copy_dir(rune, &dir.join("RUNE_1245620"), &mut backup)?;
    }
    if backup.files == 0 {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no save files found"));
    }

    let readme = format!(
        "Резервная копия сохранений Elden Ring ({stamp}).\r\n\r\n\
         Восстановление: закройте игру и скопируйте содержимое папки AppData_Roaming_EldenRing \
         в %APPDATA%\\EldenRing (с заменой файлов).\r\n\
         Папка RUNE_1245620 (если есть) — данные эмулятора Steam ({RUNE_DIR}).\r\n"
    );
    // UTF-8 с BOM, чтобы Блокнот точно открыл кириллицу.
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(readme.as_bytes());
    fs::write(dir.join("КАК_ВОССТАНОВИТЬ.txt"), bytes)?;
    Ok(backup)
}

fn copy_dir(src: &Path, dst: &Path, backup: &mut Backup) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&from, &to, backup)?;
        } else {
            let size = fs::copy(&from, &to)?;
            if fs::metadata(&to)?.len() != fs::metadata(&from)?.len() {
                return Err(io::Error::other(format!("size mismatch: {}", to.display())));
            }
            backup.files += 1;
            backup.bytes += size;
        }
    }
    Ok(())
}
