use std::ffi::c_void;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
};

use crate::error::{WinitResult, set_last_error};

#[repr(u32)]
pub enum WinitWindowEventType {
    CloseRequested = 0,
}

#[repr(C)]
pub struct WinitWindowEvent {
    pub window_id: u64,
    pub event_type: WinitWindowEventType,
}

pub struct WinitEventLoop {
    pub(crate) inner: Option<EventLoop<()>>,
}

type WinitResumedCallback =
    Option<unsafe extern "C" fn(event_loop: *const ActiveEventLoop, user_data: *mut c_void)>;

type WinitWindowEventCallback = Option<
    unsafe extern "C" fn(
        event_loop: *const ActiveEventLoop,
        event: WinitWindowEvent,
        user_data: *mut c_void,
    ),
>;

#[repr(C)]
pub struct WinitWindowCallbacks {
    pub user_data: *mut c_void,
    pub resumed: WinitResumedCallback,
    pub window_event: WinitWindowEventCallback,
}

struct WinitNativeApp {
    callbacks: WinitWindowCallbacks,
}

impl ApplicationHandler for WinitNativeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(callback) = self.callbacks.resumed {
            unsafe { callback(event_loop, self.callbacks.user_data) };
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let winit_event = match event {
            WindowEvent::CloseRequested => WinitWindowEvent {
                window_id: window_id.into(),
                event_type: WinitWindowEventType::CloseRequested,
            },
            _ => return,
        };

        if let Some(callback) = self.callbacks.window_event {
            unsafe { callback(event_loop, winit_event, self.callbacks.user_data) };
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_new() -> *mut WinitEventLoop {
    match EventLoop::new() {
        Ok(el) => Box::into_raw(Box::new(WinitEventLoop { inner: Some(el) })),
        Err(e) => {
            set_last_error(WinitResult::EventLoopError, e);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_run(
    event_loop: *mut WinitEventLoop,
    callbacks: WinitWindowCallbacks,
) -> WinitResult {
    let Some(el) = (unsafe { event_loop.as_mut() }) else {
        set_last_error(WinitResult::NullPointer, "event_loop is NULL");
        return WinitResult::NullPointer;
    };

    let Some(event_loop) = el.inner.take() else {
        set_last_error(WinitResult::EventLoopError, "event_loop already ran");
        return WinitResult::EventLoopError;
    };

    let mut app = WinitNativeApp { callbacks };

    match event_loop.run_app(&mut app) {
        Ok(()) => WinitResult::Success,
        Err(e) => {
            set_last_error(WinitResult::EventLoopError, e);
            WinitResult::EventLoopError
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_exit(event_loop: *const ActiveEventLoop) -> WinitResult {
    let Some(event_loop) = (unsafe { event_loop.as_ref() }) else {
        set_last_error(WinitResult::NullPointer, "event_loop is NULL");
        return WinitResult::NullPointer;
    };

    event_loop.exit();
    WinitResult::Success
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_drop(event_loop: *mut WinitEventLoop) {
    if !event_loop.is_null() {
        unsafe {
            drop(Box::from_raw(event_loop));
        }
    }
}
