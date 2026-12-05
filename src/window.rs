use std::ffi::{CStr, c_char};

use winit::{dpi::LogicalSize, event_loop::ActiveEventLoop, window::Window};

use crate::error::{WinitResult, set_last_error};

#[repr(C)]
pub struct WinitWindowAttributes {
    title: *const c_char,
    width: u32,
    height: u32,
    resizable: bool,
}

pub struct WinitWindow {
    inner: Window,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_new(
    active_el: *const ActiveEventLoop,
    window_attrs: WinitWindowAttributes,
) -> *mut WinitWindow {
    let Some(active_el) = (unsafe { active_el.as_ref() }) else {
        set_last_error(WinitResult::NullPointer, "active_event_loop is NULL");
        return std::ptr::null_mut();
    };

    let mut attrs = Window::default_attributes()
        .with_inner_size(LogicalSize::new(window_attrs.width, window_attrs.height))
        .with_resizable(window_attrs.resizable);

    if !window_attrs.title.is_null() {
        let title = unsafe { CStr::from_ptr(window_attrs.title) }.to_string_lossy();
        attrs = attrs.with_title(title);
    }

    match active_el.create_window(attrs) {
        Ok(window) => Box::into_raw(Box::new(WinitWindow { inner: window })),
        Err(e) => {
            set_last_error(WinitResult::OsError, e);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_id(window: *const WinitWindow) -> u64 {
    unsafe { window.as_ref() }.map_or(0, |w| w.inner.id().into())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_drop(window: *mut WinitWindow) {
    if !window.is_null() {
        unsafe {
            drop(Box::from_raw(window));
        }
    }
}
