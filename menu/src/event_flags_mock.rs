//! Имитация флагов событий для предпросмотра: Варрэ и Патчес «мертвы».

use std::collections::HashMap;

use once_cell::sync::Lazy;
use parking_lot::Mutex;

static FLAGS: Lazy<Mutex<HashMap<u32, bool>>> = Lazy::new(|| {
    let mut m = HashMap::new();
    for base in [3180u32, 3680] {
        m.insert(base + 3, true);
    }
    m.insert(3941, true); // Бок враждебен
    m.insert(3940, true);
    Mutex::new(m)
});

pub fn available() -> bool {
    true
}

pub fn get(flag: u32) -> Option<bool> {
    Some(*FLAGS.lock().get(&flag).unwrap_or(&false))
}

pub fn set(flag: u32, state: bool) -> bool {
    FLAGS.lock().insert(flag, state);
    true
}
