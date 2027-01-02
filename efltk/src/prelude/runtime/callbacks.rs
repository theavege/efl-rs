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
        let _efl = super::super::lock_efl();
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

pub(crate) fn attach_item_del_cb<T>(item: *mut crate::ElmObjectItem, data: *mut Callback<T>) {
    if item.is_null() {
        unsafe { drop_boxed_callback::<T>(data as *mut c_void) };
        return;
    }
    unsafe { elm_object_item_del_cb_set(item.cast(), Some(item_del_cb::<T>)) };
}

unsafe extern "C" fn item_del_cb<T>(
    data: *mut c_void,
    widget: *mut Evas_Object,
    event_info: *mut c_void,
) {
    note_item_deleted(event_info.cast::<crate::ElmObjectItem>());
    unsafe { drop_smart_cb::<T>(data, widget, event_info) };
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
