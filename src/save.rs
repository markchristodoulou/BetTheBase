//! Keeps the run and the best round between visits: a small folder on a computer, the browser's own storage on the web.

#[derive(Clone, Copy)]
pub enum Slot {
    Run,
    Best,
    /// Diamonds and what they bought.
    Vault,
    Settings,
}

#[cfg(target_arch = "wasm32")]
mod store {
    // These live in web/index.html.
    extern "C" {
        fn save_put(slot: u32, text: *const u8, len: u32);
        fn save_len(slot: u32) -> u32;
        fn save_get(slot: u32, into: *mut u8, len: u32);
        /// 0 when it is not allowed, 1 for a window, 2 for the full screen.
        fn page_full() -> u32;
        /// 1 when fingers are the main way to point.
        fn page_touch() -> u32;
        /// 0 when this page counts nothing, 1 when the player turned it off, 2 when it is on.
        fn stats_state() -> u32;
        fn stats_switch();
        fn stats_tell(text: *const u8, len: u32);
    }
    /// Whether play is being counted, or None where that never happens.
    pub fn counting() -> Option<bool> {
        let now = unsafe { stats_state() };
        (now > 0).then_some(now == 2)
    }
    pub fn switch_counting() {
        unsafe { stats_switch() }
    }
    /// Tells the page what happened: a name, and facts as JSON.
    pub fn tell(what: &str, facts: &str) {
        let text = format!("{what}\n{facts}");
        unsafe { stats_tell(text.as_ptr(), text.len() as u32) }
    }
    /// Whether the game fills the screen now, or None when this page may not do that.
    pub fn full_screen(_: bool) -> Option<bool> {
        let now = unsafe { page_full() };
        (now > 0).then_some(now == 2)
    }
    pub fn touch() -> bool {
        unsafe { page_touch() == 1 }
    }
    pub fn put(slot: super::Slot, text: &str) {
        unsafe { save_put(slot as u32, text.as_ptr(), text.len() as u32) }
    }
    pub fn get(slot: super::Slot) -> Option<String> {
        let len = unsafe { save_len(slot as u32) };
        let mut bytes = vec![0u8; len as usize];
        unsafe { save_get(slot as u32, bytes.as_mut_ptr(), len) };
        String::from_utf8(bytes).ok().filter(|s| !s.is_empty())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod store {
    use std::{env, fs, path::PathBuf};

    /// Only the page on the web counts anything.
    pub fn counting() -> Option<bool> {
        None
    }
    pub fn switch_counting() {}
    pub fn tell(_: &str, _: &str) {}

    /// On a computer the game always knows and always may.
    pub fn full_screen(now: bool) -> Option<bool> {
        Some(now)
    }
    pub fn touch() -> bool {
        false
    }

    fn file(slot: super::Slot) -> Option<PathBuf> {
        let home = env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
        Some(home.join("bet-the-base").join(["run.txt", "best.txt", "vault.txt", "settings.txt"][slot as usize]))
    }
    pub fn put(slot: super::Slot, text: &str) {
        // Not being able to save must never stop the game.
        if let Some(f) = file(slot) {
            let _ = f.parent().map(fs::create_dir_all);
            let _ = fs::write(f, text);
        }
    }
    pub fn get(slot: super::Slot) -> Option<String> {
        fs::read_to_string(file(slot)?).ok().filter(|s| !s.is_empty())
    }
}

/// An empty text forgets the slot.
pub use store::{counting, full_screen, get, put, switch_counting, tell, touch};
