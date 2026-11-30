use super::*;

type CallbackPanicHook = dyn Fn(&str) + Send + Sync + 'static;

fn callback_panic_hook() -> &'static Mutex<std::sync::Arc<CallbackPanicHook>> {
    static HOOK: OnceLock<Mutex<std::sync::Arc<CallbackPanicHook>>> = OnceLock::new();
    HOOK.get_or_init(|| {
        Mutex::new(std::sync::Arc::new(|message| {
            eprintln!("{message}");
        }))
    })
}

/// Set the process-wide hook used to report panics caught in EFL callbacks.
///
/// The hook receives a diagnostic string containing the callback context and
/// panic message. By default, diagnostics are written to standard error.
/// Panics remain contained at the FFI boundary; a panicking reporting hook is
/// also contained and reported to standard error.
///
/// # Example
///
/// ```no_run
/// use efltk::prelude::set_callback_panic_hook;
///
/// set_callback_panic_hook(|message| eprintln!("application: {message}"));
/// ```
pub fn set_callback_panic_hook(hook: impl Fn(&str) + Send + Sync + 'static) {
    let mut current = callback_panic_hook()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    *current = std::sync::Arc::new(hook);
}

pub(crate) fn catch_callback_unwind<T>(
    context: &'static str,
    callback: impl FnOnce() -> T,
) -> Option<T> {
    catch_unwind(AssertUnwindSafe(callback)).map_or_else(
        |payload| {
            let detail = payload
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("non-string panic payload");
            let message = format!("efltk: panic in {context}: {detail}");
            let hook = callback_panic_hook()
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone();
            if catch_unwind(AssertUnwindSafe(|| hook(&message))).is_err() {
                eprintln!("efltk: callback panic reporting hook panicked: {message}");
            }
            None
        },
        Some,
    )
}

#[cfg(test)]
mod callback_panic_tests {
    use super::*;

    #[test]
    fn caught_callback_panic_is_reported_to_the_configured_hook() {
        let reported = std::sync::Arc::new(Mutex::new(None));
        let reported_by_hook = std::sync::Arc::clone(&reported);
        set_callback_panic_hook(move |message| {
            *reported_by_hook.lock().unwrap() = Some(message.to_owned());
        });

        assert_eq!(
            catch_callback_unwind("test callback", || panic!("callback exploded")),
            None
        );
        assert_eq!(
            reported.lock().unwrap().as_deref(),
            Some("efltk: panic in test callback: callback exploded")
        );

        set_callback_panic_hook(|message| eprintln!("{message}"));
    }
}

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

#[cfg(test)]
mod liveness_tests {
    use super::*;

    #[test]
    fn widget_invalidation_marks_all_handles_dead() {
        let obj = 1usize as *mut Evas_Object;
        let first = Rc::new(Cell::new(true));
        let alias = Rc::clone(&first);
        OBJECT_LIVENESS.with(|registry| {
            registry
                .borrow_mut()
                .insert(obj as usize, Rc::downgrade(&first));
        });

        invalidate_widget(obj);

        assert!(!first.get());
        assert!(!alias.get());
    }

    #[test]
    fn item_invalidation_marks_all_handles_dead() {
        let item_ptr = 2usize as *mut Evas_Object;
        let alive = Rc::new(Cell::new(true));
        let item = crate::WidgetItem(NonNull::new(item_ptr), PhantomData, Rc::clone(&alive));
        ITEM_LIVENESS.with(|registry| {
            registry.borrow_mut().insert(
                item_ptr as usize,
                ItemLiveness {
                    alive: Rc::downgrade(&alive),
                    callback_installed: true,
                },
            );
        });

        invalidate_item(item_ptr);

        assert!(!item.is_set());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| item.as_raw())).is_err());
    }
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
    let c_args: Vec<CString> = std::env::args()
        .map(|arg| arg.to_cstring())
        .collect::<EflResult<_>>()?;

    let c_args_ptr: Vec<*const i8> = c_args.iter().map(|arg| arg.as_ptr()).collect();

    let init_count =
        unsafe { elm_init(c_args_ptr.len() as i32, c_args_ptr.as_ptr() as *mut *mut i8) };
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
    let (window, mut timer) = func();
    window.show();
    unsafe { elm_run() };
    timer.del();
    if window.is_set() {
        window.del();
    }
    Ok(())
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    #[test]
    fn run_with_guard_shuts_down_when_creator_panics() {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = run_with_guard(|| panic!("creator panicked"));
        }));
        assert!(result.is_err());

        let init_count = unsafe { elm_init(0, std::ptr::null_mut()) };
        assert_eq!(init_count, 1, "EFL was not shut down after the panic");
        unsafe { elm_shutdown() };
    }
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

/// Spawn a function on the EFL main loop thread.
///
/// This is the sanctioned way to marshal work from background threads back to
/// the main thread where EFL objects live. The function will be executed
/// asynchronously on the main thread via Ecore's thread-safe call mechanism.
///
/// # Threading Model
///
/// EFL objects are **not thread-safe** and must only be accessed from the main loop thread.
/// This function allows you to safely schedule work on the main thread from any thread.
///
/// # Usage
///
/// ```no_run
/// use efltk::prelude::*;
/// use efltk::Window;
/// use std::thread;
///
/// fn main() {
///     run(|| {
///         let win = Window::new("app", "Threading");
///
///         // Spawn a background thread
///         thread::spawn(|| {
///             // Do some work...
///
///             // Then marshal back to main thread
///             spawn_main(|| {
///                 // This closure runs on the main thread
///                 println!("Back on main thread");
///             });
///         });
///
///         win
///     }).unwrap();
/// }
/// ```
///
/// # Implementation
///
/// The closure must be `Send` because it is transferred to Ecore's main loop
/// from the calling thread.
pub fn spawn_main<F: FnOnce() + Send + 'static>(func: F) {
    let data = Box::into_raw(Box::new(func)).cast::<c_void>();
    unsafe {
        ecore_main_loop_thread_safe_call_async(Some(spawn_main_callback::<F>), data);
    }
}

unsafe extern "C" fn spawn_main_callback<F: FnOnce() + Send + 'static>(data: *mut c_void) {
    if data.is_null() {
        return;
    }

    let func = unsafe { Box::from_raw(data.cast::<F>()) };
    let _ = catch_callback_unwind("spawn_main callback", func);
}

#[cfg(test)]
mod spawn_main_tests {
    use super::*;
    use std::thread;

    #[test]
    fn schedules_worker_closure_on_main_loop_thread() {
        unsafe {
            ecore_init();
        }

        let main_thread = thread::current().id();
        let (sender, receiver) = std::sync::mpsc::channel();
        let worker = thread::spawn(move || {
            spawn_main(move || {
                sender.send(thread::current().id()).unwrap();
                unsafe {
                    ecore_main_loop_quit();
                }
            });
        });

        unsafe {
            ecore_main_loop_begin();
        }
        worker.join().expect("worker thread panicked");
        let callback_thread = receiver.recv().expect("callback was not scheduled");
        unsafe {
            ecore_shutdown();
        }

        assert_eq!(callback_thread, main_thread);
    }
}

impl crate::Timer {
    /// Create a timer, returning an error if EFL cannot schedule it.
    ///
    /// Use this constructor when timer creation failure must be handled.
    pub fn try_new<F: FnMut() -> bool + 'static>(timeout: f64, func: F) -> EflResult<Self> {
        let state = Rc::new(crate::TimerState::default());
        let callback = Box::new(EcoreTimerCallback {
            func: Box::new(func),
            state: Rc::clone(&state),
        });
        let raw_ptr = Box::into_raw(callback);
        let timer =
            unsafe { ecore_timer_add(timeout, Some(ecore_task_cb), raw_ptr.cast::<c_void>()) };
        let Some(timer) = NonNull::new(timer) else {
            // SAFETY: EFL rejected timer creation, so it will never own this callback data.
            unsafe { drop(Box::from_raw(raw_ptr)) };
            return Err(EflError::NullTimer);
        };
        state.timer.set(Some(timer));

        Ok(crate::Timer {
            state,
            owns_callback: true,
            _not_send: PhantomData,
        })
    }

    /// Create a timer.
    ///
    /// If EFL cannot schedule the timer, this convenience constructor returns
    /// an empty timer (`is_set()` is `false`). Use [`Timer::try_new`] to handle
    /// creation failure explicitly.
    pub fn new<F: FnMut() -> bool + 'static>(timeout: f64, func: F) -> Self {
        Self::try_new(timeout, func).unwrap_or_default()
    }
    pub fn as_ptr(&self) -> *mut Ecore_Timer {
        self.state.timer.get().expect("Empty Ecore_Timer!").as_ptr()
    }
    pub fn is_set(&self) -> bool {
        self.state.timer.get().is_some()
    }
    /// Stop the timer and free its callback.
    ///
    /// No-op on an empty wrapper. If the timer already fired its last tick
    /// (`FnMut` returned `false`), the callback was freed then.
    pub fn del(&mut self) {
        let Some(timer) = self.state.timer.take() else {
            return;
        };
        if self.state.running.get() {
            self.state.cancelled.set(true);
            return;
        }
        unsafe {
            let data = ecore_timer_del(timer.as_ptr());
            if self.owns_callback {
                drop_timer_callback(data);
            }
        }
    }
}

type EcoreCb = dyn FnMut() -> bool;

pub(crate) struct EcoreTimerCallback {
    pub(crate) func: Box<EcoreCb>,
    pub(crate) state: Rc<crate::TimerState>,
}

pub(crate) unsafe fn drop_timer_callback(data: *mut c_void) {
    if !data.is_null() {
        let _ = catch_callback_unwind("timer callback cleanup", || unsafe {
            drop(Box::from_raw(data as *mut EcoreTimerCallback));
        });
    }
}

pub(crate) struct Callback<T> {
    func: std::cell::UnsafeCell<Box<dyn FnMut(T)>>,
    active: Cell<usize>,
    deleted: Cell<bool>,
}

pub(crate) fn box_callback<T: WidgetExt + 'static, F: FnMut(T) + 'static>(
    func: F,
) -> *mut Callback<T> {
    Box::into_raw(Box::new(Callback {
        func: std::cell::UnsafeCell::new(Box::new(func)),
        active: Cell::new(0),
        deleted: Cell::new(false),
    }))
}

pub(crate) unsafe fn drop_boxed_callback<T>(data: *mut c_void) {
    if data.is_null() {
        return;
    }
    let callback = unsafe { &*(data as *mut Callback<T>) };
    if callback.active.get() != 0 {
        callback.deleted.set(true);
        return;
    }
    let _ = catch_callback_unwind("widget callback cleanup", || unsafe {
        drop(Box::from_raw(data as *mut Callback<T>));
    });
}

struct CallbackExecution<T> {
    data: *mut Callback<T>,
}

impl<T> CallbackExecution<T> {
    unsafe fn new(data: *mut c_void) -> Self {
        let callback = unsafe { &*(data as *mut Callback<T>) };
        callback.active.set(callback.active.get().saturating_add(1));
        Self {
            data: data as *mut Callback<T>,
        }
    }
}

impl<T> Drop for CallbackExecution<T> {
    fn drop(&mut self) {
        let callback = unsafe { &*self.data };
        let active = callback.active.get();
        debug_assert!(active > 0);
        callback.active.set(active - 1);
        if active == 1 && callback.deleted.get() {
            unsafe { drop_boxed_callback::<T>(self.data.cast()) };
        }
    }
}

pub(crate) unsafe extern "C" fn smart_cb<T: WidgetExt>(
    data: *mut c_void,
    object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    if data.is_null() || object.is_null() {
        return;
    }
    let _execution = unsafe { CallbackExecution::<T>::new(data) };
    let _ = catch_callback_unwind("widget callback", || unsafe {
        let callback = &*(data as *mut Callback<T>);
        (&mut *callback.func.get())(widget_from_efl::<T>(object));
    });
}

unsafe extern "C" fn drop_smart_cb<T>(
    data: *mut c_void,
    _object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    unsafe { drop_boxed_callback::<T>(data) }
}

unsafe extern "C" fn drop_smart_cb_on_del<T>(
    data: *mut c_void,
    _e: *mut Evas,
    _object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    unsafe { drop_boxed_callback::<T>(data) }
}

pub(crate) fn install_widget_callback<T: WidgetExt + 'static, F: FnMut(T) + 'static>(
    obj: *mut Evas_Object,
    sign: Signal,
    func: F,
) {
    if obj.is_null() {
        return;
    }
    let raw_ptr = box_callback(func);
    let event = sign.as_ref().expect_cstring("set_callback");
    unsafe {
        evas_object_smart_callback_add(
            obj,
            event.as_ptr(),
            Some(smart_cb::<T>),
            raw_ptr as *mut c_void,
        );
        evas_object_event_callback_add(
            obj,
            Evas_Callback_Type_EVAS_CALLBACK_DEL,
            Some(drop_smart_cb_on_del::<T>),
            raw_ptr as *mut c_void,
        );
    }
}

pub(crate) fn attach_item_del_cb<T>(item: *mut Evas_Object, data: *mut Callback<T>) {
    if item.is_null() {
        unsafe { drop_boxed_callback::<T>(data as *mut c_void) };
        return;
    }
    unsafe { elm_object_item_del_cb_set(item, Some(item_del_cb::<T>)) };
}

unsafe extern "C" fn item_del_cb<T>(
    data: *mut c_void,
    widget: *mut Evas_Object,
    event_info: *mut c_void,
) {
    invalidate_item(event_info.cast::<Evas_Object>());
    unsafe { drop_smart_cb::<T>(data, widget, event_info) };
}

unsafe extern "C" fn item_liveness_deleted(
    _data: *mut c_void,
    _widget: *mut Evas_Object,
    event_info: *mut c_void,
) {
    invalidate_item(event_info.cast::<Evas_Object>());
}

fn invalidate_item(item: *mut Evas_Object) {
    if let Some(alive) = ITEM_LIVENESS.with(|registry| {
        registry
            .borrow_mut()
            .remove(&(item as usize))
            .and_then(|item| item.alive.upgrade())
    }) {
        alive.set(false);
    }
}

pub(crate) fn eina_list_len(mut list: *const Eina_List) -> u32 {
    let mut count = 0;
    while !list.is_null() {
        count += 1;
        list = unsafe { (*list).next };
    }
    count
}

unsafe extern "C" fn genlist_text_get(
    data: *mut c_void,
    _obj: *mut Evas_Object,
    _part: *const c_char,
) -> *mut c_char {
    if data.is_null() {
        return std::ptr::null_mut();
    }
    catch_callback_unwind("genlist label callback", || {
        let bytes = unsafe { CStr::from_ptr(data as *const c_char) }.to_bytes();
        CString::new(bytes)
            .map(CString::into_raw)
            .unwrap_or(std::ptr::null_mut())
    })
    .unwrap_or(std::ptr::null_mut())
}

unsafe extern "C" fn genlist_label_del(data: *mut c_void, _obj: *mut Evas_Object) {
    if data.is_null() {
        return;
    }
    let _ = catch_callback_unwind("genlist label cleanup", || unsafe {
        drop(CString::from_raw(data as *mut c_char));
    });
}

pub(crate) fn genlist_label_class() -> *mut Elm_Genlist_Item_Class {
    let itc = unsafe { elm_genlist_item_class_new() };
    if !itc.is_null() {
        unsafe {
            (*itc).item_style = c"default".as_ptr();
            (*itc).func.text_get = Some(genlist_text_get);
            (*itc).func.del = Some(genlist_label_del);
        }
    }
    itc
}

pub(crate) fn gengrid_label_class() -> *mut Elm_Gengrid_Item_Class {
    let itc = unsafe { elm_gengrid_item_class_new() };
    if !itc.is_null() {
        unsafe {
            (*itc).item_style = c"default".as_ptr();
            (*itc).func.text_get = Some(genlist_text_get);
            (*itc).func.del = Some(genlist_label_del);
        }
    }
    itc
}

unsafe extern "C" fn slideshow_item_get(
    data: *mut c_void,
    obj: *mut Evas_Object,
) -> *mut Evas_Object {
    if data.is_null() || obj.is_null() {
        return std::ptr::null_mut();
    }
    catch_callback_unwind("slideshow item callback", || {
        let img = unsafe { elm_image_add(obj) };
        if img.is_null() {
            return std::ptr::null_mut();
        }
        unsafe { elm_image_file_set(img, data as *const c_char, std::ptr::null()) };
        img
    })
    .unwrap_or(std::ptr::null_mut())
}

pub(crate) fn slideshow_image_class() -> *const Elm_Slideshow_Item_Class {
    static ITC: OnceLock<Elm_Slideshow_Item_Class> = OnceLock::new();
    ITC.get_or_init(|| Elm_Slideshow_Item_Class {
        func: Elm_Slideshow_Item_Class_Func {
            get: Some(slideshow_item_get),
            del: Some(genlist_label_del),
        },
    })
}

pub(crate) unsafe extern "C" fn ecore_task_cb(data: *mut c_void) -> Eina_Bool {
    if data.is_null() {
        return false as Eina_Bool;
    }
    let callback = unsafe { &mut *(data as *mut EcoreTimerCallback) };
    callback.state.running.set(true);
    let keep = catch_callback_unwind("timer callback", || (callback.func)()).unwrap_or(false);
    callback.state.running.set(false);
    if !keep || callback.state.cancelled.replace(false) {
        callback.state.timer.set(None);
        unsafe { drop_timer_callback(data) };
        return false as Eina_Bool;
    }
    keep as Eina_Bool
}

#[cfg(test)]
mod timer_callback_tests {
    use super::*;
    use std::cell::RefCell;

    struct DropProbe(Rc<Cell<bool>>);

    impl Drop for DropProbe {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }

    #[test]
    fn one_shot_timer_clears_state_and_drops_callback() {
        let state = Rc::new(crate::TimerState::default());
        state.timer.set(NonNull::new(1usize as *mut Ecore_Timer));
        let dropped = Rc::new(Cell::new(false));
        let probe = DropProbe(Rc::clone(&dropped));
        let callback = Box::new(EcoreTimerCallback {
            func: Box::new(move || {
                let _ = &probe;
                false
            }),
            state: Rc::clone(&state),
        });
        let data = Box::into_raw(callback).cast::<c_void>();

        assert_eq!(unsafe { ecore_task_cb(data) }, false as Eina_Bool);
        assert!(state.timer.get().is_none());
        assert!(dropped.get());
    }

    #[test]
    fn deletion_during_callback_defers_callback_drop_until_return() {
        let state = Rc::new(crate::TimerState::default());
        state.timer.set(NonNull::new(1usize as *mut Ecore_Timer));
        let timer = Rc::new(RefCell::new(Some(crate::Timer {
            state: Rc::clone(&state),
            owns_callback: true,
            _not_send: PhantomData,
        })));
        let dropped = Rc::new(Cell::new(false));
        let probe = DropProbe(Rc::clone(&dropped));
        let drop_state = Rc::clone(&dropped);
        let callback = Box::new(EcoreTimerCallback {
            func: Box::new(move || {
                let _ = &probe;
                timer.borrow_mut().take().unwrap().del();
                assert!(!drop_state.get());
                true
            }),
            state: Rc::clone(&state),
        });
        let data = Box::into_raw(callback).cast::<c_void>();

        assert_eq!(unsafe { ecore_task_cb(data) }, false as Eina_Bool);
        assert!(state.timer.get().is_none());
        assert!(dropped.get());
    }
}

impl crate::WidgetItem {
    pub fn as_raw(&self) -> *mut Evas_Object {
        assert!(self.is_set(), "Empty Evas_Object!");
        self.0.expect("Empty Evas_Object!").as_ptr()
    }
    /// Wraps a raw EFL item pointer.
    ///
    /// # Safety
    /// `obj` must be null or a live item pointer returned by EFL on the current
    /// EFL main thread. It must remain live while this wrapper is used.
    pub unsafe fn from_raw(obj: *mut Evas_Object) -> Self {
        Self(
            NonNull::new(obj),
            PhantomData,
            Rc::new(Cell::new(!obj.is_null())),
        )
    }
    fn from_efl(obj: *mut Evas_Object) -> Self {
        Self(NonNull::new(obj), PhantomData, item_liveness(obj))
    }
    /// Returns `true` while this handle refers to a live item.
    pub fn is_set(&self) -> bool {
        self.0.is_some() && self.2.get()
    }
    pub fn text(&self) -> String {
        unsafe {
            let ptr = elm_object_item_part_text_get(self.as_raw(), std::ptr::null());
            if !ptr.is_null() {
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            } else {
                String::new()
            }
        }
    }
    /// Deletes the native item and invalidates all tracked handles to it.
    pub fn del(&self) {
        if self.is_set() {
            let item = self.as_raw();
            unsafe { elm_object_item_del(item) };
            self.2.set(false);
            invalidate_item(item);
        }
    }
}

/// Wraps a pointer just returned by an EFL API. Internal callers must only pass
/// null or a live pointer owned by the current EFL main loop.
pub(crate) fn widget_item_from_efl(obj: *mut Evas_Object) -> crate::WidgetItem {
    crate::WidgetItem::from_efl(obj)
}

thread_local! {
    static OBJECT_LIVENESS: RefCell<HashMap<usize, Weak<Cell<bool>>>> =
        RefCell::new(HashMap::new());
    static ITEM_LIVENESS: RefCell<HashMap<usize, ItemLiveness>> =
        RefCell::new(HashMap::new());
}

struct ItemLiveness {
    alive: Weak<Cell<bool>>,
    callback_installed: bool,
}

pub(crate) fn widget_liveness(obj: *mut Evas_Object) -> Option<Rc<Cell<bool>>> {
    if obj.is_null() {
        return None;
    }

    OBJECT_LIVENESS.with(|registry| {
        let mut registry = registry.borrow_mut();
        let key = obj as usize;
        if let Some(alive) = registry.get(&key).and_then(Weak::upgrade) {
            return Some(alive);
        }

        let alive = Rc::new(Cell::new(true));
        registry.insert(key, Rc::downgrade(&alive));
        let callback_data = Box::into_raw(Box::new(Rc::clone(&alive))).cast::<c_void>();
        unsafe {
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_DEL,
                Some(widget_deleted),
                callback_data,
            );
        }
        Some(alive)
    })
}

pub(crate) fn invalidate_widget(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }

    if let Some(alive) = OBJECT_LIVENESS.with(|registry| {
        registry
            .borrow_mut()
            .remove(&(obj as usize))
            .and_then(|alive| alive.upgrade())
    }) {
        alive.set(false);
    }
}

fn item_liveness(obj: *mut Evas_Object) -> Rc<Cell<bool>> {
    if obj.is_null() {
        return Rc::new(Cell::new(false));
    }
    let (alive, install_callback) = ITEM_LIVENESS.with(|registry| {
        let mut registry = registry.borrow_mut();
        let key = obj as usize;
        let item = registry.entry(key).or_insert_with(|| ItemLiveness {
            alive: Weak::new(),
            callback_installed: false,
        });
        let alive = item
            .alive
            .upgrade()
            .unwrap_or_else(|| Rc::new(Cell::new(true)));
        item.alive = Rc::downgrade(&alive);
        let install_callback = !item.callback_installed;
        item.callback_installed = true;
        (alive, install_callback)
    });
    if install_callback {
        unsafe {
            elm_object_item_del_cb_set(obj, Some(item_liveness_deleted));
        }
    }
    alive
}

unsafe extern "C" fn widget_deleted(
    data: *mut c_void,
    _evas: *mut Evas,
    object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    if data.is_null() {
        return;
    }
    let alive = unsafe { Box::from_raw(data as *mut Rc<Cell<bool>>) };
    alive.set(false);
    let _ = catch_callback_unwind("widget liveness cleanup", || {
        OBJECT_LIVENESS.with(|registry| {
            registry.borrow_mut().remove(&(object as usize));
        });
    });
}
