#![allow(non_snake_case)]
mod event_loop;
mod window;

#[repr(i32)]
pub enum WinitResult {
    None = 1,
    Success = 0,
    NullPointer = -1,
}
