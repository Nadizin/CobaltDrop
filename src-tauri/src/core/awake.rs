use std::sync::{Mutex, OnceLock};

#[derive(Default)]
struct Held {
    downloads: bool,
    manual: bool,
}

fn cell() -> &'static Mutex<Held> {
    static HELD: OnceLock<Mutex<Held>> = OnceLock::new();
    HELD.get_or_init(|| Mutex::new(Held::default()))
}

pub fn sync(active: bool) {
    let Ok(mut held) = cell().lock() else {
        return;
    };
    held.downloads = active
        && (held.downloads
            || crate::storage::config::load_settings_standalone()
                .advanced
                .prevent_sleep);
}

pub fn set_manual(on: bool) -> bool {
    let Ok(mut held) = cell().lock() else {
        return false;
    };
    held.manual = on;
    true
}
