//! The process's DPI awareness, declared before any window is made.
//!
//! A program that declares nothing is DPI-unaware: Windows tells it 96 DPI
//! and a desktop scaled to match, and stretches its windows by the
//! display's scale. At 200% every window size it sets is two physical
//! pixels per unit, so the borderless window that stays a pixel short of
//! its monitor for Composed Flip (`larp_gpu` `Borderless::stays_short`)
//! leaves two rows of desktop showing (#2511), and no window can be an odd
//! number of physical pixels tall. A thread's per-monitor context around
//! `SetWindowPos` does not help: the window keeps the awareness it was
//! made with, and 1439 rows asked of an unaware window at 200% come out
//! 1440. Per-monitor aware (v2), every size, place and cursor position is
//! in physical pixels, as Windows' own "Override high DPI scaling:
//! Application" makes it.
//!
//! `LARP_DPI_SCALED` (a switch word): declare nothing and leave the
//! windows to Windows' scaling, as before.

/// `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`.
const PER_MONITOR_V2: isize = -4;

#[link(name = "user32")]
unsafe extern "system" {
    fn SetProcessDpiAwarenessContext(context: isize) -> i32;
}

/// First thing in `main`, before the host or the title makes a window.
pub fn declare() {
    if larp_core::switch::on("LARP_DPI_SCALED") {
        tracing::info!("display: LARP_DPI_SCALED, windows are left to Windows' DPI scaling");
        return;
    }
    // SAFETY: a plain call with a documented constant.
    if unsafe { SetProcessDpiAwarenessContext(PER_MONITOR_V2) } != 0 {
        tracing::info!("display: the process is per-monitor DPI aware (v2); window sizes are physical pixels");
    } else {
        // Already declared (a compatibility override or a manifest), or
        // a Windows before 10 1703.
        tracing::debug!(
            error = %std::io::Error::last_os_error(),
            "display: the process's DPI awareness is not changed"
        );
    }
}

#[cfg(test)]
mod tests {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetThreadDpiAwarenessContext() -> isize;
        fn AreDpiAwarenessContextsEqual(first: isize, second: isize) -> i32;
    }

    #[test]
    fn a_new_thread_after_declaring_is_per_monitor_aware() {
        super::declare();
        // A thread that sets no context of its own has the process's.
        let aware = std::thread::spawn(|| {
            // SAFETY: inspects the current thread's context only.
            unsafe { AreDpiAwarenessContextsEqual(GetThreadDpiAwarenessContext(), super::PER_MONITOR_V2) != 0 }
        })
        .join()
        .unwrap();
        assert!(aware);
    }
}
