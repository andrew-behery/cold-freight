//! Return control to the browser between frames. Keep simulation, input,
//! rendering and serialization identical to the desktop game.
use std::ffi::c_void;

unsafe extern "C" {
    fn emscripten_set_main_loop_arg(
        frame: extern "C" fn(*mut c_void),
        user: *mut c_void,
        fps: i32,
        simulate_infinite_loop: bool,
    );
    fn emscripten_cancel_main_loop();
    fn web_stopped();
    fn web_persist();
}

pub fn persist() {
    unsafe { web_persist() }
}

pub fn drive<F: FnMut() -> bool + 'static>(frame: F) {
    extern "C" fn tick<F: FnMut() -> bool>(user: *mut c_void) {
        // requestAnimationFrame calls us serially on the single browser thread.
        // Cancel the callback before freeing its owned session on quit.
        let frame = unsafe { &mut *user.cast::<F>() };
        if !frame() {
            unsafe {
                emscripten_cancel_main_loop();
                drop(Box::from_raw(user.cast::<F>()));
                web_stopped();
            }
        }
    }
    let user = Box::into_raw(Box::new(frame)).cast::<c_void>();
    unsafe { emscripten_set_main_loop_arg(tick::<F>, user, 0, false) };
}
