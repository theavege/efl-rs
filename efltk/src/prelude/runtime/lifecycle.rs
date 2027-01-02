use super::*;

/// Start the EFL main loop with a window.
///
/// Initializes EFL, creates the window from `func`, then runs until the last
/// window closes. Used by [`Component::run`] and standalone examples such as
/// `examples/snake.rs`.
///
/// # Panics
///
/// Run the EFL main loop with a window creator function.
///
/// This initializes EFL, creates a window using the provided function, shows it,
/// runs the event loop, and shuts down EFL when the loop exits.
///
/// # Behavior
///
/// - Initializes EFL with command-line arguments
/// - Sets quit policy to exit when the last window is closed
/// - Shows the created window
/// - Runs the EFL main loop (`elm_run`)
/// - Shuts down EFL when the loop exits
///
/// # Re-entrancy
///
/// Calling `run` multiple times in succession is supported - each call will
/// initialize, run, and shut down EFL. However, calling `run` from within an
/// already-running event loop (e.g., from a callback) will deadlock.
///
/// # Exit from Callback
///
/// To exit the event loop from a callback, use [`exit()`] or [`Window::del()`].
/// The loop will terminate cleanly and `run` will return.
///
/// # Errors
///
/// Returns an error if command-line arguments contain null bytes.
///
/// # Example
///
/// ```no_run
/// use efltk::prelude::*;
/// use efltk::{Window, Label};
///
/// fn main() {
///     run(|| {
///         let win = Window::new("my-app", "Hello");
///         Label::new(&win).with_text("Hello, World!");
///         win
///     }).expect("Failed to run application");
/// }
/// ```
pub fn run(func: impl Fn() -> crate::Window) -> EflResult<()> {
    run_with_guard(|| (func(), crate::Timer::default()))
}

struct EflLifecycleGuard;

impl Drop for EflLifecycleGuard {
    fn drop(&mut self) {
        unsafe { elm_shutdown() };
    }
}

/// Run the EFL event loop while retaining an application guard.
///
/// This is the underlying implementation of [`run()`]. The guard is dropped after
/// the event loop exits and before EFL shuts down. This is useful for
/// component timers, which must stop before `elm_shutdown`.
///
/// # Behavior
///
/// Same as [`run()`], but accepts a function that returns both a window and a guard.
/// The guard is dropped after the event loop exits, allowing cleanup before shutdown.
///
/// # Errors
///
/// Returns an error if command-line arguments contain null bytes or EFL
/// initialization fails.
///
/// # Example
///
/// ```no_run
/// use efltk::prelude::*;
/// use efltk::Window;
///
/// fn main() {
///     run_with_guard(|| {
///         let win = Window::new("my-app", "Hello");
///         let timer = Timer::new(1.0, || false);
///         (win, timer)
///     }).expect("Failed to run application");
/// }
/// ```
pub fn run_with_guard(func: impl Fn() -> (crate::Window, crate::Timer)) -> EflResult<()> {
    let _efl = super::lock_efl();
    let c_args: Vec<CString> = std::env::args()
        .map(|arg| arg.to_cstring())
        .collect::<EflResult<_>>()?;

    // `elm_init` follows the C `main` contract: `argv[argc]` is null.
    let mut c_args_ptr: Vec<*mut i8> = c_args.iter().map(|arg| arg.as_ptr() as *mut i8).collect();
    c_args_ptr.push(std::ptr::null_mut());

    let init_count = unsafe { elm_init((c_args_ptr.len() - 1) as i32, c_args_ptr.as_mut_ptr()) };
    if init_count <= 0 {
        return Err(EflError::Other("EFL initialization failed".to_string()));
    }
    let _lifecycle = EflLifecycleGuard;

    unsafe {
        elm_policy_set(
            Elm_Policy_ELM_POLICY_QUIT,
            Elm_Policy_Quit_ELM_POLICY_QUIT_LAST_WINDOW_CLOSED as i32,
        );
    }
    let (window, mut _timer) = func();
    window.show();
    unsafe { elm_run() };
    Ok(())
}

/// Exit the EFL main loop.
///
/// This function terminates the EFL main loop by calling `efl_exit(0)`.
/// The event loop will unwind and [`run()`] or [`run_with_guard()`] will return.
///
/// # Usage
///
/// Call this from a widget callback to exit the application:
///
/// ```no_run
/// use efltk::prelude::*;
/// use efltk::{Window, Button};
///
/// fn main() {
///     run(|| {
///         let win = Window::new("my-app", "Exit Example");
///         Button::new(&win)
///             .with_text("Exit")
///             .with_callback(|_| exit());
///         win
///     }).unwrap();
/// }
/// ```
///
/// # Safety
///
/// This function is safe to call from any context, including widget callbacks.
/// It will not cause memory leaks or undefined behavior.
pub fn exit() {
    unsafe {
        efl_exit(0);
    };
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    #[test]
    fn run_with_guard_shuts_down_when_creator_panics() {
        // Hold the lock across the follow-up init too. `run_with_guard` locks
        // again on this thread; another test must not enter EFL in between.
        let _efl = super::super::lock_efl();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = run_with_guard(|| panic!("creator panicked"));
        }));
        assert!(result.is_err());

        let init_count = unsafe { elm_init(0, std::ptr::null_mut()) };
        assert_eq!(init_count, 1, "EFL was not shut down after the panic");
        unsafe { elm_shutdown() };
    }
}
