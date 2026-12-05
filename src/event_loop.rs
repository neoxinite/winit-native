use winit::event_loop::EventLoop;

pub struct WinitEventLoop {
    pub(crate) inner: EventLoop<()>,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_new() -> *mut WinitEventLoop {
    std::ptr::null_mut()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_EventLoop_drop(event_loop: *mut WinitEventLoop) {
    if !event_loop.is_null() {
        unsafe {
            drop(Box::from_raw(event_loop));
        }
    }
}
