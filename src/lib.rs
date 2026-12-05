#![allow(non_snake_case)]

#[repr(i32)]
pub enum WinitResult {
    None = 1,
    Success = 0,
    NullPointer = -1,
}

pub unsafe extern "C" fn winit_EventLoop_new() -> WinitResult {
    WinitResult::Success
}
