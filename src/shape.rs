use iced::window::Window;

#[cfg(windows)]
pub fn apply(window: &dyn Window, rounded: bool) {
    use iced::window::raw_window_handle::RawWindowHandle;

    let Ok(handle) = window.window_handle() else {
        return;
    };
    if let RawWindowHandle::Win32(handle) = handle.as_raw() {
        win32::apply(handle.hwnd.get(), rounded);
    }
}

#[cfg(not(windows))]
pub fn apply(_window: &dyn Window, _rounded: bool) {}

#[cfg(windows)]
mod win32 {
    use std::ffi::c_void;

    const CORNER_PREFERENCE: u32 = 33;
    const ROUND: u32 = 2;
    const RADIUS: i32 = 10;

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
        fn GetClientRect(hwnd: isize, rect: *mut Rect) -> i32;
        fn ClientToScreen(hwnd: isize, point: *mut Point) -> i32;
        fn GetDpiForWindow(hwnd: isize) -> u32;
        fn SetWindowRgn(hwnd: isize, region: isize, redraw: i32) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateRoundRectRgn(
            left: i32,
            top: i32,
            right: i32,
            bottom: i32,
            width: i32,
            height: i32,
        ) -> isize;
        fn DeleteObject(object: isize) -> i32;
    }

    pub fn apply(hwnd: isize, rounded: bool) {
        let preference = ROUND;
        let native = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                CORNER_PREFERENCE,
                (&raw const preference).cast(),
                size_of::<u32>() as u32,
            )
        } >= 0;
        if native {
            return;
        }
        if !rounded {
            unsafe { SetWindowRgn(hwnd, 0, 1) };
            return;
        }

        let mut window = Rect::default();
        let mut client = Rect::default();
        let mut origin = Point::default();
        let measured = unsafe {
            GetWindowRect(hwnd, &mut window) != 0
                && GetClientRect(hwnd, &mut client) != 0
                && ClientToScreen(hwnd, &mut origin) != 0
        };
        if !measured {
            return;
        }

        let left = origin.x - window.left;
        let top = origin.y - window.top;
        let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as i32;
        let diameter = 2 * RADIUS * dpi / 96;
        unsafe {
            let region = CreateRoundRectRgn(
                left,
                top,
                left + client.right + 1,
                top + client.bottom + 1,
                diameter,
                diameter,
            );
            if region != 0 && SetWindowRgn(hwnd, region, 1) == 0 {
                DeleteObject(region);
            }
        }
    }
}
