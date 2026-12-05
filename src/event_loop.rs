use winit::event_loop::EventLoop;

use crate::error::{WinitResult, set_last_error};

pub struct WinitEventLoop {
    pub(crate) inner: EventLoop<()>,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_new() -> *mut WinitEventLoop {
    match EventLoop::new() {
        Ok(el) => Box::into_raw(Box::new(WinitEventLoop { inner: el })),
        Err(e) => {
            set_last_error(WinitResult::EventLoopError, e.to_string());
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_drop(event_loop: *mut WinitEventLoop) {
    if !event_loop.is_null() {
        unsafe {
            drop(Box::from_raw(event_loop));
        }
    }
}
