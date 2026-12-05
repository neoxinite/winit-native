use std::ffi::c_void;
use winit::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};

use winit::{event_loop::ActiveEventLoop, window::Window};

use crate::{
    error::{WinitResult, set_last_error},
    window_attributes::WinitWindowAttributes,
};

pub struct WinitWindow {
    inner: Window,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub enum WinitHandleType {
    Wayland,
    Xlib,
    Xcb,
    Win32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WinitWaylandHandle {
    pub surface: *mut c_void,
    pub display: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WinitXlibHandle {
    pub window: u64,
    pub display: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WinitXcbHandle {
    pub window: u32,
    pub connection: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union WinitWindowHandleData {
    pub wayland: WinitWaylandHandle,
    pub xlib: WinitXlibHandle,
    pub xcb: WinitXcbHandle,
    pub win32: WinitWin32Handle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WinitWindowHandle {
    pub handle_type: WinitHandleType,
    pub data: WinitWindowHandleData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WinitWin32Handle {
    pub hwnd: usize,
    pub hinstance: usize,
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

    match active_el.create_window(window_attrs.into()) {
        Ok(window) => Box::into_raw(Box::new(WinitWindow { inner: window })),
        Err(e) => {
            set_last_error(WinitResult::OsError, e);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_id(window: *const WinitWindow) -> u64 {
    if !window.is_null() {
        return unsafe { window.as_ref() }.map_or(0, |w| w.inner.id().into());
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_handle(
    window: *const WinitWindow,
    out_handle: *mut WinitWindowHandle,
) -> WinitResult {
    let Some(window) = (unsafe { window.as_ref() }) else {
        set_last_error(WinitResult::NullPointer, "window is NULL");
        return WinitResult::NullPointer;
    };
    let Some(out) = (unsafe { out_handle.as_mut() }) else {
        set_last_error(WinitResult::NullPointer, "out_handle is NULL");
        return WinitResult::NullPointer;
    };

    let (Ok(wh), Ok(dh)) = (window.inner.window_handle(), window.inner.display_handle()) else {
        set_last_error(
            WinitResult::OsError,
            "failed to get raw window/display handle",
        );
        return WinitResult::OsError;
    };

    *out = match (wh.as_raw(), dh.as_raw()) {
        (RawWindowHandle::Wayland(w), RawDisplayHandle::Wayland(d)) => WinitWindowHandle {
            handle_type: WinitHandleType::Wayland,
            data: WinitWindowHandleData {
                wayland: WinitWaylandHandle {
                    surface: w.surface.as_ptr(),
                    display: d.display.as_ptr(),
                },
            },
        },
        (RawWindowHandle::Xlib(w), RawDisplayHandle::Xlib(d)) => WinitWindowHandle {
            handle_type: WinitHandleType::Xlib,
            data: WinitWindowHandleData {
                xlib: WinitXlibHandle {
                    window: w.window,
                    display: d.display.map_or(std::ptr::null_mut(), |p| p.as_ptr()),
                },
            },
        },
        (RawWindowHandle::Xcb(w), RawDisplayHandle::Xcb(d)) => WinitWindowHandle {
            handle_type: WinitHandleType::Xcb,
            data: WinitWindowHandleData {
                xcb: WinitXcbHandle {
                    window: w.window.get(),
                    connection: d.connection.map_or(std::ptr::null_mut(), |p| p.as_ptr()),
                },
            },
        },
        (RawWindowHandle::Win32(w), _) => WinitWindowHandle {
            handle_type: WinitHandleType::Win32,
            data: WinitWindowHandleData {
                win32: WinitWin32Handle {
                    hwnd: w.hwnd.get() as usize,
                    hinstance: w.hinstance.map_or(0, |h| h.get() as usize),
                },
            },
        },
        _ => {
            set_last_error(WinitResult::OsError, "unsupported window handle type");
            return WinitResult::OsError;
        }
    };

    WinitResult::Success
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_Window_drop(window: *mut WinitWindow) {
    if !window.is_null() {
        unsafe {
            drop(Box::from_raw(window));
        }
    }
}
