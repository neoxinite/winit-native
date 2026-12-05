use std::ffi::c_char;

use crate::event_loop::WinitEventLoop;

#[repr(C)]
pub struct WinitWindowAttributes {
    title: *const c_char,
    width: u32,
    height: u32,
    resizable: bool,
}

pub struct WinitWindow {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_new(
    event_loop: *mut WinitEventLoop,
    window_attr: WinitWindowAttributes,
) -> *mut WinitEventLoop {
    std::ptr::null_mut()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_drop(window: *mut WinitWindow) {
    if !window.is_null() {
        unsafe {
            drop(Box::from_raw(window));
        }
    }
}
