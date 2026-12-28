//! How long work takes, on a computer that others work on too: the time of the processor that this thread has had, not
//! the time on the wall.

#[cfg(target_os = "linux")]
pub fn spent() -> f64 {
    #[repr(C)]
    struct Spec(i64, i64);
    extern "C" {
        fn clock_gettime(which: i32, to: *mut Spec) -> i32;
    }
    const THREAD: i32 = 3;
    let mut s = Spec(0, 0);
    // SAFETY: it fills those two numbers, and only fails for clocks that are not there.
    unsafe { clock_gettime(THREAD, &mut s) };
    s.0 as f64 + s.1 as f64 * 1e-9
}

#[cfg(not(target_os = "linux"))]
pub fn spent() -> f64 {
    thread_local!(static BEGAN: std::time::Instant = std::time::Instant::now());
    BEGAN.with(|b| b.elapsed().as_secs_f64())
}
