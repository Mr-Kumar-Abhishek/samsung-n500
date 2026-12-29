//! `#![cfg_attr(target_arch = "wasm32", no_std)]` WebAssembly C-ABI bindings for the Samsung N500 Rust OS.

#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use n500_drivers::keypad::{Key, KeyEvent};
use n500_drivers::lcd::FB_BYTES;
use n500_os::N500Os;

struct OsCell(UnsafeCell<Option<N500Os>>);
unsafe impl Sync for OsCell {}

static OS: OsCell = OsCell(UnsafeCell::new(None));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_os<R>(f: impl FnOnce(&mut N500Os) -> R) -> Option<R> {
    let slot = unsafe { &mut *OS.0.get() };
    slot.as_mut().map(f)
}

#[no_mangle]
pub extern "C" fn n500_init() {
    let mut os = N500Os::new();
    os.boot();
    unsafe { *OS.0.get() = Some(os); }
}

#[no_mangle]
pub extern "C" fn n500_tick() {
    let _ = with_os(|os| {
        os.handle_tick(1000);
        os.render();
    });
}

#[no_mangle]
pub extern "C" fn n500_key(code: u32, long_press: u32) {
    if let Some(key) = Key::from_code(code) {
        let ev = if long_press != 0 { KeyEvent::long_press(key) } else { KeyEvent::press(key) };
        let _ = with_os(|os| {
            os.handle_key(ev);
            os.render();
        });
    }
}

#[no_mangle]
pub extern "C" fn n500_fb_ptr() -> *const u8 {
    with_os(|os| os.fb.as_bytes().as_ptr()).unwrap_or(core::ptr::null())
}

#[no_mangle]
pub extern "C" fn n500_fb_len() -> usize {
    FB_BYTES
}

#[no_mangle]
pub extern "C" fn n500_backlight() -> u32 {
    with_os(|os| u32::from(os.fb.blue_backlight)).unwrap_or(1)
}

#[no_mangle]
pub extern "C" fn n500_led() -> u32 {
    with_os(|os| os.fb.led as u32).unwrap_or(2)
}

#[no_mangle]
pub extern "C" fn n500_color() -> u32 {
    with_os(|os| os.fs.casing_color as u32).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_ffi_boots_and_renders_128x64() {
        n500_init();
        assert_eq!(n500_fb_len(), 1024);
        let ptr = n500_fb_ptr();
        assert!(!ptr.is_null());
        n500_tick();
        n500_key(12, 0);
        let bytes = unsafe { core::slice::from_raw_parts(ptr, n500_fb_len()) };
        assert!(bytes.iter().any(|&b| b != 0));
    }
}
