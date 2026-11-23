//! Флаги событий игры (CSEventFlagMan).
//!
//! Чтение — обход структуры CSFD4VirtualMemoryFlag (раскладка по fromsoftware-rs,
//! crates/eldenring/src/cs/event_flag.rs). Запись — через игровую функцию
//! SetEventFlag (сигнатура из таблицы Hexinton), чтобы игра сама учла изменение.
//! Адреса ищутся по сигнатурам, поэтому не зависят от точной сборки 1.17.x.

use std::ffi::c_void;

use once_cell::sync::Lazy;
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_GUARD, PAGE_NOACCESS};
use windows::Win32::System::Threading::GetCurrentProcess;

/// `mov rdi, [rip+X]; test rdi, rdi; ...; xor al, al; jmp` — загрузка указателя на CSEventFlagMan.
const EVENT_FLAG_MAN_AOB: &str = "48 8B 3D ?? ?? ?? ?? 48 85 FF ?? ?? 32 C0 E9";
/// Начало функции SetEventFlag(man, &flag_id, state).
const SET_EVENT_FLAG_AOB: &str =
    "48 89 5C 24 08 48 89 74 24 18 57 48 83 EC 30 48 8B DA 41 0F B6 F8 8B 12 48 8B F1 85 D2 0F 84";

struct Addresses {
    /// Адрес статической переменной, где лежит указатель на CSEventFlagMan.
    man_static: usize,
    set_fn: Option<usize>,
}

static ADDRESSES: Lazy<Option<Addresses>> = Lazy::new(|| {
    let module = module_range()?;
    let man_hit = scan(module, &parse_aob(EVENT_FLAG_MAN_AOB))?;
    let rel = read::<i32>(man_hit + 3)?;
    let man_static = (man_hit as isize + 7 + rel as isize) as usize;
    let set_fn = scan(module, &parse_aob(SET_EVENT_FLAG_AOB));
    log::info!("event flags: man static {man_static:#x}, SetEventFlag {set_fn:x?}");
    Some(Addresses { man_static, set_fn })
});

/// Сигнатуры найдены — функции флагов доступны.
pub fn available() -> bool {
    ADDRESSES.is_some()
}

/// Состояние флага; `None`, если флаговая система ещё не загружена или блок не найден.
pub fn get(flag: u32) -> Option<bool> {
    let addrs = ADDRESSES.as_ref()?;
    let man = read::<usize>(addrs.man_static)?;
    if man == 0 {
        return None;
    }
    let (block, offset) = locate(man, flag)?;
    let byte = read::<u8>(block + offset / 8)?;
    Some(byte & (1 << (7 - offset % 8)) != 0)
}

/// Устанавливает флаг. Возвращает false, если флаги ещё недоступны.
pub fn set(flag: u32, state: bool) -> bool {
    let Some(addrs) = ADDRESSES.as_ref() else { return false };
    let Some(man) = read::<usize>(addrs.man_static).filter(|&m| m != 0) else { return false };

    if let Some(f) = addrs.set_fn {
        type SetEventFlagFn = extern "system" fn(*mut c_void, *const u32, u8);
        let set_fn: SetEventFlagFn = unsafe { std::mem::transmute(f) };
        let id = flag;
        set_fn(man as *mut c_void, &id, state as u8);
        return get(flag) == Some(state);
    }

    // Запасной путь: правим бит напрямую.
    let Some((block, offset)) = locate(man, flag) else { return false };
    let addr = (block + offset / 8) as *mut u8;
    let mask = 1u8 << (7 - offset % 8);
    unsafe {
        let v = *addr;
        *addr = if state { v | mask } else { v & !mask };
    }
    true
}

/// Находит блок флагов: (адрес блока, номер флага внутри группы).
fn locate(man: usize, flag: u32) -> Option<(usize, usize)> {
    // CSFD4VirtualMemoryFlag лежит в начале CSEventFlagMan.
    let divisor = read::<u32>(man + 0x1c)?;
    let holder_size = read::<u32>(man + 0x20)? as usize;
    let blocks = read::<usize>(man + 0x28)?;
    if divisor != 1000 || holder_size == 0 || holder_size > 0x1000 {
        return None; // раскладка не та, что ожидаем — ничего не трогаем
    }
    let group = flag / divisor;
    let offset = (flag % divisor) as usize;

    // flag_block_descriptors: MSVC std::map<u32, Descriptor> { allocator, head, size }.
    let head = read::<usize>(man + 0x38)?;
    let mut node = read::<usize>(head + 0x08)?; // head->parent == корень
    for _ in 0..64 {
        if node == 0 || read::<u8>(node + 0x19)? != 0 {
            return None; // дошли до листа-заглушки
        }
        let key = read::<u32>(node + 0x20)?;
        if group < key {
            node = read::<usize>(node)?;
        } else if group > key {
            node = read::<usize>(node + 0x10)?;
        } else {
            let mode = read::<u32>(node + 0x28)?;
            let block = match mode {
                1 => blocks + read::<u32>(node + 0x30)? as usize * holder_size,
                2 => read::<usize>(node + 0x30)?,
                _ => return None,
            };
            return (block != 0).then_some((block, offset));
        }
    }
    None
}

// Память

/// Безопасное чтение из своего процесса (не падает на неверном адресе).
pub fn read<T: Copy>(addr: usize) -> Option<T> {
    let mut value = std::mem::MaybeUninit::<T>::uninit();
    let mut read = 0usize;
    unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            addr as *const c_void,
            value.as_mut_ptr() as *mut c_void,
            std::mem::size_of::<T>(),
            Some(&mut read),
        )
        .ok()?;
        (read == std::mem::size_of::<T>()).then(|| value.assume_init())
    }
}

/// Диапазон образа eldenring.exe в памяти.
fn module_range() -> Option<(usize, usize)> {
    let base = unsafe { GetModuleHandleW(None).ok()?.0 as usize };
    let e_lfanew = read::<u32>(base + 0x3c)? as usize;
    let size_of_image = read::<u32>(base + e_lfanew + 0x50)? as usize;
    Some((base, size_of_image))
}

fn parse_aob(pattern: &str) -> Vec<Option<u8>> {
    pattern
        .split_whitespace()
        .map(|b| if b.starts_with('?') { None } else { u8::from_str_radix(b, 16).ok() })
        .collect()
}

/// Первое вхождение шаблона в читаемых страницах модуля.
fn scan((base, size): (usize, usize), pattern: &[Option<u8>]) -> Option<usize> {
    let end = base + size;
    let mut addr = base;
    while addr < end {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        let got = unsafe {
            VirtualQuery(Some(addr as *const c_void), &mut info, std::mem::size_of::<MEMORY_BASIC_INFORMATION>())
        };
        if got == 0 {
            break;
        }
        let region_start = info.BaseAddress as usize;
        let region_end = (region_start + info.RegionSize).min(end);
        let readable = info.State == MEM_COMMIT
            && (info.Protect & PAGE_NOACCESS).0 == 0
            && (info.Protect & PAGE_GUARD).0 == 0;
        if readable && region_end > region_start {
            let bytes = unsafe { std::slice::from_raw_parts(region_start as *const u8, region_end - region_start) };
            if let Some(i) = bytes.windows(pattern.len()).position(|w| {
                w.iter().zip(pattern).all(|(b, p)| p.is_none_or(|p| p == *b))
            }) {
                return Some(region_start + i);
            }
        }
        addr = region_end.max(addr + 0x1000);
    }
    None
}
