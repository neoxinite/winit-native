use std::{
    cell::RefCell,
    ffi::{CString, c_char},
};

#[repr(i32)]
#[derive(Clone, Copy)]
pub enum WinitResult {
    #[allow(unused)] None = 1,
    Success = 0,
    NullPointer = -1,
    EventLoopError = -2,
    OsError = -3,
}

thread_local! {
    static LAST_ERROR: RefCell<(WinitResult, Option<CString>)> =
        RefCell::new((WinitResult::Success, None))
}

pub(crate) fn set_last_error(wr: WinitResult, msg: impl ToString) {
    let cstr = CString::new(msg.to_string()).ok();
    LAST_ERROR.with_borrow_mut(|err| *err = (wr, cstr));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_get_last_error(out: *mut *const c_char) -> WinitResult {
    LAST_ERROR.with_borrow(|(result, msg)| {
        if !out.is_null() {
            unsafe {
                *out = msg.as_ref().map_or(std::ptr::null(), |s| s.as_ptr());
            }
        }
        *result
    })
}
