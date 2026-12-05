use std::ffi::{CStr, CString, c_char};

use winit::{dpi::LogicalSize, window::WindowAttributes};

#[repr(C)]
pub struct WinitWindowAttributes {
    pub title: *const c_char,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn winit_WindowAttributes_default() -> WinitWindowAttributes {
    WindowAttributes::default().into()
}

impl From<WindowAttributes> for WinitWindowAttributes {
    fn from(value: WindowAttributes) -> Self {
        let (width, height) = match value.inner_size {
            Some(size) => {
                let logical = size.to_logical::<u32>(1.0);
                (logical.width, logical.height)
            }
            None => (0, 0),
        };

        let title = if value.title == "winit window" {
            c"winit window".as_ptr()
        } else {
            CString::new(value.title).map_or(std::ptr::null_mut(), CString::into_raw)
        };

        Self {
            title,
            width,
            height,
            resizable: value.resizable,
        }
    }
}

impl From<WinitWindowAttributes> for WindowAttributes {
    fn from(value: WinitWindowAttributes) -> Self {
        let mut attrs = WindowAttributes::default().with_resizable(value.resizable);

        if value.width > 0 && value.height > 0 {
            attrs = attrs.with_inner_size(LogicalSize::new(value.width, value.height));
        }

        if !value.title.is_null() {
            let title = unsafe { CStr::from_ptr(value.title) }.to_string_lossy();
            attrs = attrs.with_title(title);
        }

        attrs
    }
}
