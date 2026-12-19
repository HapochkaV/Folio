//! AppKit uses a shared desktop in points, even across different backing scales.
//! GPUI converts those points to pixels when it draws each panel.
use crate::popup::ScreenRect;
#[cfg(not(any(test, feature = "test-support")))]
use crate::popup::{InFront, Monitor};
use gpui::{Pixels, Point, point, px};

unsafe extern "C" {
    fn folioWindowNumber(view: *mut std::ffi::c_void) -> isize;
    fn folioOrigin(number: isize, xy: *mut f64);
    #[cfg(not(any(test, feature = "test-support")))]
    fn folioScreen(index: usize, out: *mut i32) -> bool;
    #[cfg(not(any(test, feature = "test-support")))]
    fn folioKeyWindow(number: isize) -> bool;
    fn folioPlaceMenu(number: isize, x: i32, y: i32, width: i32, height: i32);
    fn folioIgnoreMenu(number: isize);
}

/// Called synchronously with the live NSView borrowed from the current GPUI window.
pub(super) unsafe fn window_number(handle: raw_window_handle::AppKitWindowHandle) -> isize {
    unsafe { folioWindowNumber(handle.ns_view.as_ptr()) }
}

pub(super) fn origin(number: isize) -> Point<Pixels> {
    let mut xy = [0.; 2];
    unsafe { folioOrigin(number, xy.as_mut_ptr()) };
    point(px(xy[0] as f32), px(xy[1] as f32))
}

#[cfg(not(any(test, feature = "test-support")))]
pub(super) fn monitors() -> Vec<Monitor> {
    let mut screens = Vec::new();
    let mut r = [0; 8];
    while unsafe { folioScreen(screens.len(), r.as_mut_ptr()) } {
        screens.push(Monitor {
            bounds: ScreenRect::new(r[0], r[1], r[2], r[3]),
            work: ScreenRect::new(r[4], r[5], r[6], r[7]),
            scale: 1.,
        });
    }
    screens
}

#[cfg(not(any(test, feature = "test-support")))]
pub(super) fn whose_in_front(number: isize) -> InFront {
    if unsafe { folioKeyWindow(number) } {
        InFront::This
    } else {
        InFront::Other
    }
}

pub(super) fn in_front() -> &'static str {
    "AppKit key window"
}

pub(super) fn move_popup(number: isize, frame: ScreenRect) {
    unsafe { folioPlaceMenu(number, frame.left, frame.top, frame.width(), frame.height()) }
}

pub(super) fn pass_mouse_through(number: isize) {
    unsafe { folioIgnoreMenu(number) }
}
