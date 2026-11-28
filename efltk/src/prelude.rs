//! Prelude module containing traits, types, and utilities for EFL widgets.
//!
//! This module provides the core trait system that powers the efl-rs widget API.
//! All widget-specific functionality is defined through traits that can be
//! implemented by widget types.
//!
//! # Ownership and Lifecycle Model
//!
//! ## Widget Ownership
//!
//! efl-rs uses a **handle-based ownership model** for EFL widgets:
//!
//! - Widgets wrap raw EFL object pointers (`*mut Evas_Object`) in `Option<NonNull<Evas_Object>>`
//! - Widgets are `!Send` and `!Sync` - they are confined to the EFL main loop thread
//! - The EFL library owns the actual memory; Rust wrappers are thin handles
//! - Deleting a widget via `del()` frees the EFL object but does not affect other handles
//!
//! ## Parent-Child Relationships
//!
//! - Widgets do **not** borrow their parent's lifetime
//! - Parent widgets own their children in the EFL object tree
//! - Deleting a parent widget automatically deletes all its children
//! - Child widgets can outlive their parent in Rust (but become invalid/dangling)
//! - Use `is_set()` to check if a widget handle is still valid
//!
//! ## Threading Model
//!
//! - **All EFL objects live on the main loop thread**
//! - Widget wrappers are `!Send`/`!Sync` to enforce this at compile time
//! - The sanctioned way to marshal work to the main thread is via `Timer` callbacks
//! - For one-shot work, use `Timer::new(0.0, func)` for immediate execution
//! - For async work from other threads, spawn a thread and use `Timer` to communicate back
//!
//! # Error Handling
//!
//! - Use `try_*` methods for fallible operations (return `EflResult<T>`)
//! - Use regular methods for infallible operations or when you're certain the operation will succeed
//! - Empty widget wrappers return `Err(EflError::EmptyWidget(...))` from try_* methods
//! - String conversion uses `CStringExt::to_cstring()` which returns `Err(EflError::NullByte(...))` for strings with null bytes

pub use crate::Timer;
pub use crate::error::{CStringExt, EflError, EflResult};
pub use std::sync::mpsc::Sender;
use {
    efltk_sys::*,
    std::{
        cell::RefCell,
        ffi::{CStr, CString, c_char, c_void},
        marker::PhantomData,
        panic::{AssertUnwindSafe, catch_unwind},
        ptr::NonNull,
        rc::Rc,
        sync::{OnceLock, mpsc::channel},
    },
};

/// Signals that can be emitted by widgets.
///
/// Widgets emit signals when certain events occur, such as user interaction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Signal {
    #[default]
    Changed,
    Clicked,
    Selected,
    Unfocused,
}

impl AsRef<str> for Signal {
    fn as_ref(&self) -> &str {
        match self {
            Self::Changed => "changed",
            Self::Clicked => "clicked",
            Self::Selected => "selected",
            Self::Unfocused => "unfocused",
        }
    }
}

/// Horizontal and vertical alignment options for widgets.
///
/// Used to control how widgets are positioned within their parent containers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    #[default]
    Fill,
    Left,
    Center,
    Right,
}

impl From<Align> for f64 {
    fn from(align: Align) -> Self {
        match align {
            Align::Fill => -1.0,
            Align::Left => 0.0,
            Align::Center => 0.5,
            Align::Right => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PanelOrient {
    #[default]
    Top = 0,
    Bottom,
    Left,
    Right,
}

impl From<PanelOrient> for Elm_Panel_Orient {
    fn from(orient: PanelOrient) -> Self {
        match orient {
            PanelOrient::Top => Elm_Panel_Orient_ELM_PANEL_ORIENT_TOP,
            PanelOrient::Bottom => Elm_Panel_Orient_ELM_PANEL_ORIENT_BOTTOM,
            PanelOrient::Left => Elm_Panel_Orient_ELM_PANEL_ORIENT_LEFT,
            PanelOrient::Right => Elm_Panel_Orient_ELM_PANEL_ORIENT_RIGHT,
        }
    }
}

/// How [`BgExt`] displays its image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BgOption {
    Center,
    #[default]
    Scale,
    Stretch,
    Tile,
}

impl From<BgOption> for Elm_Bg_Option {
    fn from(option: BgOption) -> Self {
        match option {
            BgOption::Center => Elm_Bg_Option_ELM_BG_OPTION_CENTER,
            BgOption::Scale => Elm_Bg_Option_ELM_BG_OPTION_SCALE,
            BgOption::Stretch => Elm_Bg_Option_ELM_BG_OPTION_STRETCH,
            BgOption::Tile => Elm_Bg_Option_ELM_BG_OPTION_TILE,
        }
    }
}

/// Day of week for [`DayselectorExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Weekday {
    #[default]
    Sun,
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
}

impl From<Weekday> for Elm_Dayselector_Day {
    fn from(day: Weekday) -> Self {
        match day {
            Weekday::Sun => Elm_Dayselector_Day_ELM_DAYSELECTOR_SUN,
            Weekday::Mon => Elm_Dayselector_Day_ELM_DAYSELECTOR_MON,
            Weekday::Tue => Elm_Dayselector_Day_ELM_DAYSELECTOR_TUE,
            Weekday::Wed => Elm_Dayselector_Day_ELM_DAYSELECTOR_WED,
            Weekday::Thu => Elm_Dayselector_Day_ELM_DAYSELECTOR_THU,
            Weekday::Fri => Elm_Dayselector_Day_ELM_DAYSELECTOR_FRI,
            Weekday::Sat => Elm_Dayselector_Day_ELM_DAYSELECTOR_SAT,
        }
    }
}

/// Indicator/magnet position for [`ActionsliderExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActionPos {
    None,
    Left,
    #[default]
    Center,
    Right,
    All,
}

impl From<ActionPos> for Elm_Actionslider_Pos {
    fn from(pos: ActionPos) -> Self {
        match pos {
            ActionPos::None => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_NONE,
            ActionPos::Left => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_LEFT,
            ActionPos::Center => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_CENTER,
            ActionPos::Right => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_RIGHT,
            ActionPos::All => Elm_Actionslider_Pos_ELM_ACTIONSLIDER_ALL,
        }
    }
}

/// Arrow corner for [`BubbleExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BubblePos {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl From<BubblePos> for Elm_Bubble_Pos {
    fn from(pos: BubblePos) -> Self {
        match pos {
            BubblePos::TopLeft => Elm_Bubble_Pos_ELM_BUBBLE_POS_TOP_LEFT,
            BubblePos::TopRight => Elm_Bubble_Pos_ELM_BUBBLE_POS_TOP_RIGHT,
            BubblePos::BottomLeft => Elm_Bubble_Pos_ELM_BUBBLE_POS_BOTTOM_LEFT,
            BubblePos::BottomRight => Elm_Bubble_Pos_ELM_BUBBLE_POS_BOTTOM_RIGHT,
        }
    }
}

/// Animation used by [`FlipExt::go`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlipMode {
    #[default]
    RotateY,
    RotateX,
    CubeLeft,
    PageLeft,
    CrossFade,
}

impl From<FlipMode> for Elm_Flip_Mode {
    fn from(mode: FlipMode) -> Self {
        match mode {
            FlipMode::RotateY => Elm_Flip_Mode_ELM_FLIP_ROTATE_Y_CENTER_AXIS,
            FlipMode::RotateX => Elm_Flip_Mode_ELM_FLIP_ROTATE_X_CENTER_AXIS,
            FlipMode::CubeLeft => Elm_Flip_Mode_ELM_FLIP_CUBE_LEFT,
            FlipMode::PageLeft => Elm_Flip_Mode_ELM_FLIP_PAGE_LEFT,
            FlipMode::CrossFade => Elm_Flip_Mode_ELM_FLIP_CROSS_FADE,
        }
    }
}

/// Cursor styles that can be set on widgets.
///
/// Controls the mouse cursor appearance when hovering over a widget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cursor {
    #[default]
    Hand2,
    Hand1,
    Hand3,
    Bogocity,
    Xterm,
}

impl AsRef<str> for Cursor {
    fn as_ref(&self) -> &str {
        match self {
            Self::Hand1 => "hand1",
            Self::Hand2 => "hand2",
            Self::Hand3 => "hand3",
            Self::Bogocity => "bogocity",
            Self::Xterm => "xterm",
        }
    }
}

/// Scrollbar visibility for [`ScrollerExt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollPolicy {
    #[default]
    Auto,
    On,
    Off,
}

impl From<ScrollPolicy> for Elm_Scroller_Policy {
    fn from(policy: ScrollPolicy) -> Self {
        match policy {
            ScrollPolicy::Auto => Elm_Scroller_Policy_ELM_SCROLLER_POLICY_AUTO,
            ScrollPolicy::On => Elm_Scroller_Policy_ELM_SCROLLER_POLICY_ON,
            ScrollPolicy::Off => Elm_Scroller_Policy_ELM_SCROLLER_POLICY_OFF,
        }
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
/// Returns an error if:
/// - Command-line arguments contain null bytes (should never happen in practice)
/// - EFL initialization fails (extremely rare)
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

/// Run the EFL event loop while retaining an application guard.
///
/// This is the underlying implementation of [`run()`]. The guard is dropped after
/// the event loop exits and before EFL shuts down. This is useful for
/// [`ComponentMount`] handles, which must stop their timers before `elm_shutdown`.
///
/// # Behavior
///
/// Same as [`run()`], but accepts a function that returns both a window and a guard.
/// The guard is dropped after the event loop exits, allowing cleanup before shutdown.
///
/// # Errors
///
/// Returns an error if command-line arguments contain null bytes.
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
pub fn run_with_guard(func: impl Fn() -> (super::Window, super::Timer)) -> EflResult<()> {
    let c_args: Vec<CString> = std::env::args()
        .map(|arg| arg.to_cstring())
        .collect::<EflResult<_>>()?;

    let c_args_ptr: Vec<*const i8> = c_args.iter().map(|arg| arg.as_ptr()).collect();

    unsafe {
        elm_init(c_args_ptr.len() as i32, c_args_ptr.as_ptr() as *mut *mut i8);
        elm_policy_set(
            Elm_Policy_ELM_POLICY_QUIT,
            Elm_Policy_Quit_ELM_POLICY_QUIT_LAST_WINDOW_CLOSED as i32,
        );
    }
    let (window, mut timer) = func();
    window.show();
    unsafe { elm_run() };
    if !timer.is_set() {
        timer.del();
    }
    unsafe { elm_shutdown() };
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

/// Spawn a function on the EFL main loop thread.
///
/// This is the sanctioned way to marshal work from background threads back to
/// the main thread where EFL objects live. The function will be executed asynchronously
/// on the main thread via a timer with zero timeout.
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
/// This function creates a oneshot timer that executes the closure immediately on the
/// main thread. The timer is freed automatically after execution.
pub fn spawn_main<F: FnOnce() + 'static>(func: F) {
    let mut func = Some(func);
    Timer::new(0.0, move || {
        if let Some(func) = func.take() {
            func();
        }
        false
    });
}

impl super::Timer {
    pub fn new<F: FnMut() -> bool + 'static>(timeout: f64, func: F) -> Self {
        let raw_ptr: *mut Box<EcoreCb> = Box::into_raw(Box::new(Box::new(func)));
        let timer =
            unsafe { ecore_timer_add(timeout, Some(ecore_task_cb), raw_ptr as *mut c_void) };
        if timer.is_null() {
            // SAFETY: EFL rejected timer creation, so it will never own this callback data.
            unsafe { drop(Box::from_raw(raw_ptr)) };
        }
        timer_from_efl(timer)
    }
    pub fn as_ptr(&self) -> *mut Ecore_Timer {
        self.0.expect("Empty Ecore_Timer!").as_ptr()
    }
    pub fn is_set(&self) -> bool {
        self.0.is_some()
    }
    /// Stop the timer and free its callback.
    ///
    /// No-op on an empty wrapper. If the timer already fired its last tick
    /// (`FnMut` returned `false`), the callback was freed then.
    pub fn del(&mut self) {
        let Some(timer) = self.0.take() else {
            return;
        };
        unsafe {
            let data = ecore_timer_del(timer.as_ptr());
            if !data.is_null() {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    drop(Box::from_raw(data as *mut Box<EcoreCb>));
                }));
            }
        }
    }
}

type EcoreCb = dyn FnMut() -> bool;

struct Callback<T>(Box<dyn FnMut(T)>);

fn box_callback<T: WidgetExt + 'static, F: FnMut(T) + 'static>(func: F) -> *mut Callback<T> {
    Box::into_raw(Box::new(Callback(Box::new(func))))
}

unsafe fn drop_boxed_callback<T>(data: *mut c_void) {
    if data.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        drop(Box::from_raw(data as *mut Callback<T>));
    }));
}

unsafe extern "C" fn smart_cb<T: WidgetExt>(
    data: *mut c_void,
    object: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    if data.is_null() || object.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let callback = &mut *(data as *mut Callback<T>);
        (callback.0)(widget_from_efl::<T>(object));
    }));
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

fn install_widget_callback<T: WidgetExt + 'static, F: FnMut(T) + 'static>(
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

fn attach_item_del_cb<T>(item: *mut Evas_Object, data: *mut Callback<T>) {
    if item.is_null() {
        unsafe { drop_boxed_callback::<T>(data as *mut c_void) };
        return;
    }
    unsafe { elm_object_item_del_cb_set(item, Some(drop_smart_cb::<T>)) };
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
    catch_unwind(AssertUnwindSafe(|| {
        let bytes = unsafe { CStr::from_ptr(data as *const c_char) }.to_bytes();
        CString::new(bytes)
            .map(CString::into_raw)
            .unwrap_or(std::ptr::null_mut())
    }))
    .unwrap_or(std::ptr::null_mut())
}

unsafe extern "C" fn genlist_label_del(data: *mut c_void, _obj: *mut Evas_Object) {
    if data.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        drop(CString::from_raw(data as *mut c_char));
    }));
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
    catch_unwind(AssertUnwindSafe(|| {
        let img = unsafe { elm_image_add(obj) };
        if img.is_null() {
            return std::ptr::null_mut();
        }
        unsafe { elm_image_file_set(img, data as *const c_char, std::ptr::null()) };
        img
    }))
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
    let keep = catch_unwind(AssertUnwindSafe(|| unsafe {
        let func: &mut Box<EcoreCb> = &mut *(data as *mut Box<EcoreCb>);
        func()
    }))
    .unwrap_or(false);
    if !keep {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
            drop(Box::from_raw(data as *mut Box<EcoreCb>));
        }));
    }
    keep as Eina_Bool
}

impl super::WidgetItem {
    pub fn as_raw(&self) -> *mut Evas_Object {
        self.0.expect("Empty Evas_Object!").as_ptr()
    }
    /// Wraps a raw EFL item pointer.
    ///
    /// # Safety
    /// `obj` must be null or a live item pointer returned by EFL on the current
    /// EFL main thread. It must remain live while this wrapper is used.
    pub unsafe fn from_raw(obj: *mut Evas_Object) -> Self {
        Self(NonNull::new(obj), PhantomData)
    }
    pub fn is_set(&self) -> bool {
        self.0.is_some()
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
    pub fn del(&self) {
        unsafe { elm_object_item_del(self.as_raw()) };
    }
}

/// Wraps a pointer just returned by an EFL API. Internal callers must only pass
/// null or a live pointer owned by the current EFL main loop.
pub(crate) fn widget_item_from_efl(obj: *mut Evas_Object) -> super::WidgetItem {
    // SAFETY: callers pass pointers returned directly by EFL APIs.
    unsafe { super::WidgetItem::from_raw(obj) }
}

pub(crate) fn timer_from_efl(obj: *mut Ecore_Timer) -> super::Timer {
    // SAFETY: callers pass pointers returned directly by EFL APIs.
    unsafe { super::Timer::from_raw(obj) }
}

/// Trait for widgets that can have a horizontal or vertical orientation.
///
/// Widgets implementing this trait can be configured to display horizontally or vertically.
pub trait OrientExt: WidgetExt {
    fn with_horizontal(self, value: bool) -> Self;
}

/// Trait for widgets that can display and edit text.
///
/// Widgets implementing this trait can get and set their text content.
pub trait TextExt: WidgetExt {
    fn text(&self) -> String {
        unsafe {
            let ptr = elm_object_part_text_get(self.as_raw(), std::ptr::null());
            match !ptr.is_null() {
                true => CStr::from_ptr(ptr).to_string_lossy().into_owned(),
                false => String::new(),
            }
        }
    }
    fn set_text(&self, text: &str) {
        self.set_part("default", text);
    }
    /// Sets widget text, returning an error for invalid strings or an empty widget.
    fn try_set_text(&self, text: &str) -> EflResult<()> {
        self.try_set_part("default", text)
    }
    fn with_text(self, text: &str) -> Self {
        self.set_text(text);
        self
    }
    /// Sets widget text and returns the widget, or an error on failure.
    fn try_with_text(self, text: &str) -> EflResult<Self> {
        self.try_set_text(text)?;
        Ok(self)
    }
}

/// Trait for widgets that have an input value.
///
/// Widgets implementing this trait can get and set their value.
pub trait InputExt<T>: WidgetExt {
    fn value(&self) -> T;
    fn set_value(&self, value: T);
    fn with_value(self, value: T) -> Self {
        self.set_value(value);
        self
    }
    fn with_callback<F: FnMut(Self) + 'static>(self, func: F) -> Self {
        self.set_callback(Signal::Changed, func);
        self
    }
    fn with_signal<F: FnMut(Self) + 'static>(self, sign: Signal, func: F) -> Self {
        self.set_callback(sign, func);
        self
    }
    fn set_callback<F: FnMut(Self) + 'static>(&self, sign: Signal, func: F) {
        if !self.is_set() {
            return;
        }
        install_widget_callback::<Self, F>(self.as_raw(), sign, func);
    }
    fn call_signal(&self, sign: Signal) {
        self.try_call_signal(sign)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Calls a signal on the widget, returning an error for an empty widget.
    fn try_call_signal(&self, sign: Signal) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("InputExt::try_call_signal"));
        }
        let event = sign.as_ref().to_cstring()?;
        unsafe {
            evas_object_smart_callback_call(self.as_raw(), event.as_ptr(), std::ptr::null_mut());
        }
        Ok(())
    }
    fn do_callback(&self) {
        self.call_signal(Signal::Changed);
    }
}

/// Wraps a pointer returned directly by an EFL API.
/// Internal callers must ensure the pointer is null or live on the EFL main thread.
pub(crate) fn widget_from_efl<T: WidgetExt>(obj: *mut Evas_Object) -> T {
    // SAFETY: internal call sites pass pointers returned directly by EFL APIs.
    unsafe { T::from_raw(obj) }
}

/// Trait for all EFL widgets.
///
/// This is the base trait that all widgets implement.
/// Implementors must uphold the EFL object pointer invariants described by
/// [`WidgetExt::from_raw`].
///
/// # Safety
/// Implementations must only expose pointers to live objects from the current
/// EFL main thread, and must uphold the contract of `from_raw`.
pub unsafe trait WidgetExt: Sized + 'static {
    fn as_raw(&self) -> *mut Evas_Object;
    /// Wraps a raw EFL object pointer.
    ///
    /// # Safety
    /// `obj` must be null or a live `Evas_Object` returned by EFL on the current
    /// EFL main thread. It must remain live while this wrapper is used.
    unsafe fn from_raw(obj: *mut Evas_Object) -> Self;
    /// Returns `true` when this wrapper holds a live EFL object.
    fn is_set(&self) -> bool;
    fn show(&self) {
        unsafe {
            evas_object_show(self.as_raw());
        };
    }
    fn del(&self) {
        unsafe {
            evas_object_del(self.as_raw());
        };
    }
    fn parent<T: WidgetExt>(&self) -> T {
        widget_from_efl(unsafe { efl_parent_get(self.as_raw()) })
    }
    fn set_weight(&self, x: bool, y: bool) {
        unsafe {
            evas_object_size_hint_weight_set(self.as_raw(), x as u8 as f64, y as u8 as f64);
        };
    }
    fn set_align(&self, x: Align, y: Align) {
        unsafe {
            evas_object_size_hint_align_set(self.as_raw(), f64::from(x), f64::from(y));
        };
    }
    fn set_icon(&self, value: &str) {
        super::Icon::new(self).with_standard(value);
    }
    fn window(&self) -> super::Window {
        widget_from_efl::<super::Window>(unsafe { elm_win_get(self.as_raw()) })
    }
    fn geometry(&self) -> (i32, i32, i32, i32) {
        let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
        unsafe { evas_object_geometry_get(self.as_raw(), &mut x, &mut y, &mut w, &mut h) };
        (x, y, w, h)
    }
    fn with_weight(self, x: bool, y: bool) -> Self {
        self.set_weight(x, y);
        self
    }
    fn with_align(self, x: Align, y: Align) -> Self {
        self.set_align(x, y);
        self
    }
    fn with_size(self, w: i32, h: i32) -> Self {
        unsafe {
            evas_object_size_hint_min_set(self.as_raw(), w, h);
            evas_object_size_hint_max_set(self.as_raw(), w, h);
            evas_object_resize(self.as_raw(), w, h);
        };
        self.set_weight(w == -1, h == -1);
        self
    }
    fn with_min_size(self, w: i32, h: i32) -> Self {
        unsafe {
            evas_object_size_hint_min_set(self.as_raw(), w, h);
            evas_object_resize(self.as_raw(), w, h);
        };
        self
    }
    fn with_icon(self, value: &str) -> Self {
        self.set_icon(value);
        self
    }
    fn with_tooltip(self, value: &str) -> Self {
        self.set_tooltip(value);
        self
    }
    fn set_tooltip(&self, value: &str) {
        self.try_set_tooltip(value)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Sets widget tooltip, returning an error for invalid strings or an empty widget.
    fn try_set_tooltip(&self, value: &str) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_tooltip"));
        }
        let ctext = value.to_cstring()?;
        unsafe { elm_object_tooltip_text_set(self.as_raw(), ctext.as_ptr()) }
        Ok(())
    }
    /// Sets widget tooltip and returns the widget, or an error on failure.
    fn try_with_tooltip(self, value: &str) -> EflResult<Self> {
        self.try_set_tooltip(value)?;
        Ok(self)
    }
    fn with_cursor(self, cursor: Cursor) -> Self {
        self.set_cursor(cursor);
        self
    }
    fn set_cursor(&self, cursor: Cursor) -> bool {
        self.try_set_cursor(cursor).unwrap_or(false)
    }
    /// Sets widget cursor, returning an error for invalid cursor names or an empty widget.
    fn try_set_cursor(&self, cursor: Cursor) -> EflResult<bool> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_cursor"));
        }
        let name = cursor.as_ref().to_cstring()?;
        let result = unsafe { elm_object_cursor_set(self.as_raw(), name.as_ptr()) != 0 };
        Ok(result)
    }
    /// Sets widget cursor and returns the widget, or an error on failure.
    fn try_with_cursor(self, cursor: Cursor) -> EflResult<Self> {
        self.try_set_cursor(cursor)?;
        Ok(self)
    }
    fn with_disabled(self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }
    fn set_disabled(&self, disabled: bool) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_object_disabled_set(self.as_raw(), disabled as Eina_Bool) }
    }
    fn disabled(&self) -> bool {
        if !self.is_set() {
            return false;
        }
        unsafe { elm_object_disabled_get(self.as_raw()) != 0 }
    }
    fn with_defaults(self) -> Self {
        self.with_align(Align::Fill, Align::Fill)
            .with_weight(true, true)
            .with_focus(false)
    }
    fn set_part(&self, part: &str, text: &str) {
        self.try_set_part(part, text)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Sets text in a widget part, returning an error for invalid strings or an empty widget.
    fn try_set_part(&self, part: &str, text: &str) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_part"));
        }
        let c_part = part.to_cstring()?;
        let c_text = text.to_cstring()?;
        let c_part_ptr = if part.is_empty() {
            std::ptr::null()
        } else {
            c_part.as_ptr()
        };
        let c_text_ptr = if text.is_empty() {
            std::ptr::null()
        } else {
            c_text.as_ptr()
        };
        unsafe { elm_object_part_text_set(self.as_raw(), c_part_ptr, c_text_ptr) };
        Ok(())
    }

    fn with_part(self, part: &str, text: &str) -> Self {
        self.set_part(part, text);
        self
    }
    /// Sets text in a widget part and returns the widget, or an error on failure.
    fn try_with_part(self, part: &str, text: &str) -> EflResult<Self> {
        self.try_set_part(part, text)?;
        Ok(self)
    }
    fn focus(&self) -> bool {
        unsafe { elm_object_focus_get(self.as_raw()) != 0 }
    }
    fn with_focus(self, value: bool) -> Self {
        unsafe { elm_object_focus_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_content(self, obj: &impl WidgetExt, value: &str) -> Self {
        self.set_content(obj, value);
        self
    }
    fn set_content(&self, obj: &impl WidgetExt, value: &str) {
        self.try_set_content(obj, value)
            .unwrap_or_else(|err| panic!("{err}"));
    }
    /// Sets content in a widget part, returning an error for invalid strings or an empty widget.
    fn try_set_content(&self, obj: &impl WidgetExt, value: &str) -> EflResult<()> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_set_content"));
        }
        let ctext = value.to_cstring()?;
        unsafe { elm_object_part_content_set(self.as_raw(), ctext.as_ptr(), obj.as_raw()) }
        obj.show();
        Ok(())
    }
    /// Sets content in a widget part and returns the widget, or an error on failure.
    fn try_with_content(self, obj: &impl WidgetExt, value: &str) -> EflResult<Self> {
        self.try_set_content(obj, value)?;
        Ok(self)
    }
    fn content(&self, value: &str) -> Option<super::WidgetItem> {
        if !self.is_set() {
            return None;
        }
        let ctext = value.to_cstring().ok()?;
        let ptr = unsafe { elm_object_part_content_get(self.as_raw(), ctext.as_ptr()) };
        match ptr.is_null() {
            true => None,
            false => Some(widget_item_from_efl(ptr)),
        }
    }
    /// Gets content from a widget part, returning an error for invalid strings or an empty widget.
    fn try_content(&self, value: &str) -> EflResult<Option<super::WidgetItem>> {
        if !self.is_set() {
            return Err(EflError::empty_widget("WidgetExt::try_content"));
        }
        let ctext = value.to_cstring()?;
        let ptr = unsafe { elm_object_part_content_get(self.as_raw(), ctext.as_ptr()) };
        Ok(match ptr.is_null() {
            true => None,
            false => Some(widget_item_from_efl(ptr)),
        })
    }
}

/// Trait for label widgets.
///
/// Provides methods for creating and configuring label widgets.
pub trait LabelExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe {
            let ptr = elm_label_add(prt.as_raw());
            elm_object_style_set(ptr, "marker".expect_cstring("LabelExt::new").as_ptr());
            elm_label_line_wrap_set(ptr, Elm_Wrap_Type_ELM_WRAP_WORD);
            ptr
        })
        .with_defaults();
        prt.add(&elm);
        elm
    }
}
/// Trait for spinner widgets.
///
/// Provides methods for creating and configuring spinner widgets.
pub trait SpinnerExt: RangerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_spinner_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
}

/// Trait for button widgets.
///
/// Provides methods for creating and configuring button widgets.
pub trait ButtonExt: InputExt<bool> + TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_button_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false)
            .with_signal(Signal::Clicked, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
    fn with_menu(prt: &impl ContainerExt, menu: super::Menu) -> Self {
        Self::new(prt).with_cursor(Cursor::Hand1).with_callback({
            move |wgt| {
                let pos = wgt.geometry();
                menu.open(pos.0, pos.1 + pos.3);
            }
        })
    }
}

/// Trait for container widgets.
///
/// Provides methods for widgets that can contain other widgets.
///
/// # Parent-Child Lifecycle
///
/// When you add a child widget to a container:
/// - The child is **owned by the parent** in the EFL object tree
/// - Deleting the parent will automatically delete all its children
/// - Child widgets do **not** borrow the parent's lifetime in Rust
/// - Child handles can outlive their parent (but become invalid)
///
/// # Usage
///
/// ```no_run
/// use efltk::prelude::*;
/// use efltk::{Window, Box, Button};
///
/// let win = Window::new("app", "Title");
/// let box_ = Box::new(&win);
/// let button = Button::new(&box_);
/// // box_ owns button in the EFL tree
/// // Deleting box_ will also delete button
/// ```
pub trait ContainerExt: WidgetExt {
    fn add(&self, child: &impl WidgetExt) {
        self.set_content(child, "default");
        child.show();
    }
    fn inside(&self, func: impl Fn(&Self)) {
        func(self);
    }
}

/// Trait for box widgets.
///
/// Provides methods for creating and configuring box layout widgets.
pub trait BoxExt: ContainerExt + OrientExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_box_add(prt.as_raw()) })
            .with_homogeneous(false)
            .with_horizontal(false)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_homogeneous(self, value: bool) -> Self {
        unsafe { elm_box_homogeneous_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_padding(self, padding: i32) -> Self {
        unsafe { elm_box_padding_set(self.as_raw(), padding, padding) };
        self
    }
}

/// Trait for table widgets.
///
/// Grid layout: children occupy cells (`pack`), not a single `default` content slot.
pub trait TableExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_table_add(prt.as_raw()) })
            .with_homogeneous(false)
            .with_padding(0)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_homogeneous(self, value: bool) -> Self {
        if self.is_set() {
            unsafe { elm_table_homogeneous_set(self.as_raw(), value as Eina_Bool) };
        }
        self
    }
    fn with_padding(self, padding: i32) -> Self {
        if self.is_set() {
            unsafe { elm_table_padding_set(self.as_raw(), padding, padding) };
        }
        self
    }
    fn pack(&self, child: &impl WidgetExt, col: i32, row: i32, colspan: i32, rowspan: i32) {
        if !self.is_set() || !child.is_set() {
            return;
        }
        unsafe { elm_table_pack(self.as_raw(), child.as_raw(), col, row, colspan, rowspan) };
        child.show();
    }
    fn unpack(&self, child: &impl WidgetExt) {
        if !self.is_set() || !child.is_set() {
            return;
        }
        unsafe { elm_table_unpack(self.as_raw(), child.as_raw()) };
    }
    fn clear(&self, delete_children: bool) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_table_clear(self.as_raw(), delete_children as Eina_Bool) };
    }
    fn child_at<T: WidgetExt>(&self, col: i32, row: i32) -> T {
        if !self.is_set() {
            return widget_from_efl::<T>(std::ptr::null_mut());
        }
        widget_from_efl::<T>(unsafe { elm_table_child_get(self.as_raw(), col, row) })
    }
}

/// Trait for scroller widgets.
///
/// A single-child viewport. `ContainerExt::add` sets that child.
pub trait ScrollerExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_scroller_add(prt.as_raw()) })
            .with_policy(ScrollPolicy::Auto, ScrollPolicy::Auto)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_policy(self, horizontal: ScrollPolicy, vertical: ScrollPolicy) -> Self {
        self.set_policy(horizontal, vertical);
        self
    }
    fn set_policy(&self, horizontal: ScrollPolicy, vertical: ScrollPolicy) {
        if !self.is_set() {
            return;
        }
        unsafe {
            elm_scroller_policy_set(
                self.as_raw(),
                Elm_Scroller_Policy::from(horizontal),
                Elm_Scroller_Policy::from(vertical),
            )
        };
    }
    fn with_bounce(self, horizontal: bool, vertical: bool) -> Self {
        if self.is_set() {
            unsafe {
                elm_scroller_bounce_set(
                    self.as_raw(),
                    horizontal as Eina_Bool,
                    vertical as Eina_Bool,
                )
            };
        }
        self
    }
    fn region_show(&self, x: i32, y: i32, w: i32, h: i32) {
        if !self.is_set() {
            return;
        }
        unsafe { elm_scroller_region_show(self.as_raw(), x, y, w, h) };
    }
}

/// Trait for menu widgets.
///
/// Provides methods for creating and configuring popup menu widgets.
pub trait MenuExt: SelectorExt {
    fn popup(prt: &impl WidgetExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_menu_add(prt.window().as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        elm.close();
        elm
    }
    fn with_appends<F: FnMut(Self) + 'static + Clone>(self, items: &[&str], func: F) -> Self {
        for item in items {
            self.append(item, item, func.clone());
        }
        self
    }
    fn append<F: FnMut(Self) + 'static>(
        &self,
        icon: &str,
        label: &str,
        func: F,
    ) -> super::WidgetItem {
        let raw_ptr = box_callback(func);
        let c_icon = icon.expect_cstring("MenuExt::append icon");
        let c_label = label.expect_cstring("MenuExt::append label");
        let item = widget_item_from_efl(unsafe {
            elm_menu_item_add(
                self.as_raw(),
                std::ptr::null_mut(),
                c_icon.as_ptr(),
                c_label.as_ptr(),
                Some(smart_cb::<Self>),
                raw_ptr as *mut c_void,
            )
        });
        attach_item_del_cb::<Self>(
            if item.is_set() {
                item.as_raw()
            } else {
                std::ptr::null_mut()
            },
            raw_ptr,
        );
        item
    }
    fn close(&self) {
        unsafe { elm_menu_close(self.as_raw()) }
    }
    fn open(&self, x: i32, y: i32) {
        unsafe {
            elm_menu_open(self.as_raw());
            elm_menu_move(self.as_raw(), x, y);
        }
    }
}

fn home_dir() -> String {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default()
}

pub trait FileEntryExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_fileselector_entry_add(prt.as_raw()) });
        elm.set_inwin(true);
        elm.set_expandable(false);
        elm.set_folder_only(false);
        elm.set_path(&home_dir());
        prt.add(&elm);
        elm
    }
    fn set_inwin(&self, mode: bool) {
        unsafe { elm_fileselector_entry_inwin_mode_set(self.as_raw(), mode as Eina_Bool) };
    }
    fn set_expandable(&self, mode: bool) {
        unsafe { elm_fileselector_entry_expandable_set(self.as_raw(), mode as Eina_Bool) };
    }
    fn set_folder_only(&self, mode: bool) {
        unsafe { elm_fileselector_entry_folder_only_set(self.as_raw(), mode as Eina_Bool) };
    }
    fn set_path(&self, path: &str) {
        let c = path.expect_cstring("FileEntryExt::set_path");
        unsafe { elm_fileselector_current_name_set(self.as_raw(), c.as_ptr()) };
    }
}

/// Trait for check box widgets.
///
/// Provides methods for creating and configuring check box widgets.
pub trait CheckExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_check_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
}

/// Trait for range-based input widgets (Slider, Spinner).
///
/// Provides methods for widgets that have a numeric range and step values.
pub trait RangerExt: InputExt<f64> {
    fn set_step(&self, step: f64);
    fn set_range(&self, min: f64, max: f64);
    fn try_with_format(self, format: &str) -> EflResult<Self>
    where
        Self: Sized;
    fn with_format(self, format: &str) -> Self {
        self.try_with_format(format)
            .unwrap_or_else(|err| panic!("{err}"))
    }
    fn with_range(self, min: f64, max: f64) -> Self {
        self.set_range(min, max);
        self
    }
    fn with_step(self, step: f64) -> Self {
        self.set_step(step);
        self
    }
    /// Sets range and format, returning the widget or an error on failure.
    fn try_with_range_format(self, min: f64, max: f64, format: &str) -> EflResult<Self> {
        self.set_range(min, max);
        self.try_with_format(format)
    }
}

/// Trait for selector widgets (List, SegmentControl, Menu, Radio).
///
/// Provides methods for widgets that allow selection from multiple items.
pub trait SelectorExt: InputExt<i32> {
    fn add(&self, label: &str) -> super::WidgetItem {
        self.try_add(label).unwrap_or_else(|err| panic!("{err}"))
    }
    /// Adds an item to the selector, returning an error for invalid strings or an empty widget.
    fn try_add(&self, label: &str) -> EflResult<super::WidgetItem> {
        let _ = label;
        Err(EflError::Other(
            "try_add is not implemented for this selector".into(),
        ))
    }
    fn length(&self) -> u32;
    fn clear(&self);
    fn add_items(&self, items: &[&str]) {
        for item in items {
            self.add(item);
        }
    }
    /// Adds multiple items to the selector, returning an error on failure.
    fn try_add_items(&self, items: &[&str]) -> EflResult<()> {
        for item in items {
            self.try_add(item)?;
        }
        Ok(())
    }
    fn with_items(self, items: &[&str]) -> Self {
        self.add_items(items);
        self
    }
    /// Sets items and returns the widget, or an error on failure.
    fn try_with_items(self, items: &[&str]) -> EflResult<Self> {
        self.try_add_items(items)?;
        Ok(self)
    }
}
/// Trait for slider widgets.
///
/// Provides methods for creating and configuring slider widgets.
pub trait SliderExt: RangerExt + OrientExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_slider_add(prt.as_raw()) })
            .with_defaults()
            .with_horizontal(true);
        prt.add(&elm);
        elm
    }
}

/// Trait for calendar widgets.
///
/// Provides methods for creating and configuring calendar widgets.
pub trait CalendarExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe {
            let prt = elm_calendar_add(prt.as_raw());
            elm_calendar_selectable_set(prt, Elm_Calendar_Selectable_ELM_CALENDAR_SELECTABLE_DAY);
            prt
        })
        .with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_value(&self, value: super::Tm) {
        let mut tm_ = value.to_tm();
        unsafe { elm_calendar_selected_time_set(self.as_raw(), &mut tm_) };
    }
    fn value(&self) -> super::Tm {
        let mut tm_ = super::Tm::default().to_tm();
        unsafe { elm_calendar_selected_time_get(self.as_raw(), &mut tm_) };
        super::Tm::from_tm(tm_)
    }
}

/// Trait for entry widgets.
///
/// Provides methods for creating and configuring text entry widgets.
pub trait EntryExt: InputExt<String> {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_entry_add(prt.as_raw()) })
            .with_defaults()
            .with_single_line(true)
            .with_scrollable(true);
        prt.add(&elm);
        elm
    }
    fn with_editable(self, value: bool) -> Self {
        unsafe { elm_entry_editable_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_scrollable(self, value: bool) -> Self {
        unsafe { elm_entry_scrollable_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_single_line(self, value: bool) -> Self {
        unsafe { elm_entry_single_line_set(self.as_raw(), value as Eina_Bool) };
        self.set_weight(true, !value);
        self
    }
    fn with_guide(self, guide: &str) -> Self {
        self.set_part("guide", guide);
        self
    }
    fn with_password(self, value: bool) -> Self {
        unsafe { elm_entry_password_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn set_file(&self, file_: &str) {
        let file = file_.expect_cstring("EntryExt::set_file");
        unsafe {
            elm_entry_file_set(
                self.as_raw(),
                file.as_ptr(),
                Elm_Text_Format_ELM_TEXT_FORMAT_MARKUP_UTF8,
            )
        };
    }
}

/// Trait for icon widgets.
///
/// Provides methods for creating and configuring icon widgets.
pub trait IconExt: WidgetExt {
    fn new(prt: &impl WidgetExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_icon_add(prt.as_raw()) });
        prt.set_content(&elm, "icon");
        elm
    }
    fn with_standard(self, value: &str) -> Self {
        let name = value.expect_cstring("IconExt::with_standard");
        unsafe { elm_icon_standard_set(self.as_raw(), name.as_ptr()) };
        self
    }
}

/// Trait for image widgets.
///
/// Loads a file (or EET group) into an Elementary image.
pub trait ImageExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_image_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("ImageExt::set_file");
        unsafe { elm_image_file_set(self.as_raw(), cfile.as_ptr(), std::ptr::null()) != 0 }
    }
    fn with_prescale(self, size: i32) -> Self {
        if self.is_set() {
            unsafe { elm_image_prescale_set(self.as_raw(), size) };
        }
        self
    }
    fn with_aspect_fixed(self, fixed: bool) -> Self {
        if self.is_set() {
            unsafe { elm_image_aspect_fixed_set(self.as_raw(), fixed as Eina_Bool) };
        }
        self
    }
    fn object_size(&self) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        if self.is_set() {
            unsafe { elm_image_object_size_get(self.as_raw(), &mut w, &mut h) };
        }
        (w, h)
    }
}

/// Trait for separator widgets.
///
/// Provides methods for creating and configuring separator widgets.
pub trait SeparatorExt: OrientExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_separator_add(prt.as_raw()) })
            .with_defaults()
            .with_horizontal(true);
        prt.add(&elm);
        elm
    }
}

/// Trait for list widgets.
///
/// Provides methods for creating and configuring list widgets.
pub trait ListExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe {
            let ptr = elm_list_add(prt.as_raw());
            elm_list_mode_set(ptr, Elm_List_Mode_ELM_LIST_SCROLL);
            elm_list_scroller_policy_set(
                ptr,
                Elm_Scroller_Policy_ELM_SCROLLER_POLICY_AUTO,
                Elm_Scroller_Policy_ELM_SCROLLER_POLICY_AUTO,
            );
            elm_list_go(ptr);
            ptr
        })
        .with_defaults()
        .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
    fn add_item<F: FnMut(Self) + 'static>(
        &self,
        icon_: &str,
        label_: &str,
        func: F,
    ) -> super::WidgetItem {
        let raw_ptr = box_callback(func);
        let c_icon = icon_.expect_cstring("ListExt::add_item");
        let item = widget_item_from_efl(unsafe {
            elm_list_item_append(
                self.as_raw(),
                c_icon.as_ptr(),
                super::Icon::new(self).with_standard(label_).as_raw(),
                std::ptr::null_mut(),
                Some(smart_cb::<Self>),
                raw_ptr as *mut c_void,
            )
        });
        attach_item_del_cb::<Self>(
            if item.is_set() {
                item.as_raw()
            } else {
                std::ptr::null_mut()
            },
            raw_ptr,
        );
        item
    }
}

/// Trait for frame widgets.
///
/// Provides methods for creating and configuring frame widgets.
pub trait FrameExt: InputExt<bool> + ContainerExt {
    fn new(parent: &impl ContainerExt) -> Self {
        let prt = super::Box::new(parent).with_horizontal(true);
        let elm = widget_from_efl::<Self>(unsafe { elm_frame_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Clicked, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for naviframe widgets.
///
/// Provides methods for creating and configuring navigation frame widgets.
pub trait NaviframeExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_naviframe_add(prt.as_raw()) })
            .with_prev(false)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_prev(&self, value: bool) {
        unsafe { elm_naviframe_prev_btn_auto_pushed_set(self.as_raw(), value as Eina_Bool) };
    }
    fn with_prev(self, value: bool) -> Self {
        self.set_prev(value);
        self
    }
    fn set_content_preserve_on_pop(&self, value: bool) {
        unsafe { elm_naviframe_content_preserve_on_pop_set(self.as_raw(), value as Eina_Bool) };
    }
    fn push(&self, child: &impl WidgetExt) -> super::WidgetItem {
        widget_item_from_efl(unsafe {
            let item = elm_naviframe_item_push(
                self.as_raw(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                child.as_raw(),
                std::ptr::null(),
            );
            elm_naviframe_item_title_visible_set(item, 0);
            item
        })
    }
}

/// Trait for panes widgets.
///
/// Provides methods for creating and configuring panes widgets.
pub trait PanesExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_panes_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_left_size(self, size: i32) -> Self {
        unsafe {
            elm_panes_content_left_min_size_set(self.as_raw(), size);
            elm_panes_content_right_size_set(self.as_raw(), 0.0);
        };
        self
    }
    fn with_right_size(self, size: i32) -> Self {
        unsafe {
            elm_panes_content_right_min_size_set(self.as_raw(), size);
            elm_panes_content_left_size_set(self.as_raw(), 0.0);
        };
        self
    }
}

/// Trait for popup widgets.
///
/// Provides methods for creating and configuring popup dialog widgets.
pub trait PopupExt: ContainerExt + Clone
where
    Self: 'static,
{
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_popup_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_cancel<F: FnMut(super::Button) + 'static>(self, mut func: F) -> Self {
        let but = super::Button::new(&self)
            .with_text("Cancel")
            .with_callback({
                let elm = self.clone();
                move |wgt| {
                    func(wgt);
                    elm.dismiss();
                }
            });
        self.set_content(&but, "button2");
        self
    }
    fn with_timeout(self, timeout: f64) -> Self {
        match timeout > 0.0 {
            true => self.set_timeout(timeout),
            false => self.set_close(),
        }
        self
    }
    fn with_close(self) -> Self {
        self.set_close();
        self
    }
    fn with_ok<F: FnMut(super::Button) + 'static>(self, mut func: F) -> Self {
        let but = super::Button::new(&self).with_text("Ok").with_callback({
            let elm = self.clone();
            move |wgt| {
                func(wgt);
                elm.dismiss();
            }
        });
        self.set_content(&but, "button1");
        self
    }
    fn warning(prt: &impl ContainerExt, message: &str) {
        Self::new(prt)
            .with_timeout(0.0)
            .set_message("dialog-info", "WARNING", message)
    }
    fn set_message(&self, icon: &str, title: &str, text: &str) {
        self.set_content(&super::Icon::new(self).with_standard(icon), "title,icon");
        self.set_part("title,text", title);
        self.set_part("default", text);
    }
    fn set_timeout(&self, timeout: f64) {
        unsafe { elm_popup_timeout_set(self.as_raw(), timeout) };
    }
    fn set_close(&self) {
        let but = super::Button::new(self)
            .with_text("Close")
            .with_icon("close")
            .with_callback({
                let elm = self.clone();
                move |_| elm.dismiss()
            });
        self.set_content(&but, "button3");
    }
    fn dismiss(&self) {
        unsafe { elm_popup_dismiss(self.as_raw()) };
    }
}

/// Trait for progress bar widgets.
///
/// Provides methods for creating and configuring progress bar widgets.
pub trait ProgressBarExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_progressbar_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
    fn value(&self) -> f64 {
        unsafe { elm_progressbar_value_get(self.as_raw()) }
    }
    fn set_value(&self, value: f64) {
        unsafe { elm_progressbar_value_set(self.as_raw(), value) };
    }
    fn with_format(self, value: &str) -> Self {
        let ctext = value.expect_cstring("ProgressBarExt::with_format");
        unsafe { elm_progressbar_unit_format_set(self.as_raw(), ctext.as_ptr()) };
        self
    }
}

/// Trait for radio button widgets.
///
/// Provides methods for creating and configuring radio button widgets.
pub trait RadioExt: InputExt<i32> + TextExt {
    fn from_items<F: FnMut(Self) + 'static + Clone>(
        prt: &impl ContainerExt,
        items: &[&str],
        func: F,
    ) -> Self {
        let elm = Self::new(prt);
        for (idx, item) in items.iter().enumerate() {
            if idx == 0 {
                elm.set_callback(Signal::Changed, func.clone());
                elm.set_state(idx as i32);
                elm.set_text(item);
                elm.set_icon(item);
            } else {
                elm.add_group(
                    &Self::new(prt)
                        .with_callback(func.clone())
                        .with_state(idx as i32)
                        .with_text(item)
                        .with_icon(item),
                );
            }
        }
        elm.set_value(0);
        elm
    }
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_radio_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
    fn add_group(&self, child: &Self) {
        unsafe { elm_radio_group_add(child.as_raw(), self.as_raw()) };
    }
    fn set_state(&self, state: i32) {
        unsafe { elm_radio_state_value_set(self.as_raw(), state) };
    }
    fn with_state(self, state: i32) -> Self {
        self.set_state(state);
        self
    }
}

/// Trait for segment control widgets.
///
/// Provides methods for creating and configuring segment control widgets.
pub trait SegmentControlExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_segment_control_add(prt.as_raw()) })
            .with_defaults()
            .with_weight(true, false);
        prt.add(&elm);
        elm
    }
}

/// Trait for window widgets.
///
/// Provides methods for creating and configuring window widgets.
pub trait WindowExt: WidgetExt {
    fn new(id: &str, title: &str) -> Self {
        let c_id = id.expect_cstring("WindowExt::new id");
        let c_title = title.expect_cstring("WindowExt::new title");
        widget_from_efl::<Self>(unsafe {
            let ptr = elm_win_util_standard_add(c_id.as_ptr(), c_title.as_ptr());
            elm_win_autodel_set(ptr, true as Eina_Bool);
            ptr
        })
    }
    /// Creates a window, returning an error for invalid strings or a null EFL pointer.
    fn try_new(id: &str, title: &str) -> EflResult<Self> {
        let c_id = id.to_cstring()?;
        let c_title = title.to_cstring()?;
        let window = widget_from_efl::<Self>(unsafe {
            let ptr = elm_win_util_standard_add(c_id.as_ptr(), c_title.as_ptr());
            if !ptr.is_null() {
                elm_win_autodel_set(ptr, true as Eina_Bool);
            }
            ptr
        });
        if window.is_set() {
            Ok(window)
        } else {
            Err(EflError::null_widget("WindowExt::try_new"))
        }
    }
    fn with_center(self, value: bool) -> Self {
        unsafe { elm_win_center(self.as_raw(), value as Eina_Bool, value as Eina_Bool) }
        self
    }
}

/// Trait for widgets that can be updated with new values.
///
/// Provides a generic way to update widget values based on model changes.
pub trait Update<T>: WidgetExt {
    fn update(&self, value: T);
}

impl Update<i32> for super::Radio {
    fn update(&self, value: i32) {
        if self.value() != value {
            self.set_value(value);
        };
    }
}

impl Update<&String> for super::Entry {
    fn update(&self, value: &String) {
        if !self.focus() && self.text() != *value {
            self.set_text(value);
        };
    }
}

impl<T: RangerExt + 'static> Update<f64> for T {
    fn update(&self, value: f64) {
        if self.value() != value {
            self.set_value(value);
        };
    }
}

impl<T: SelectorExt + 'static> Update<i32> for T {
    fn update(&self, value: i32) {
        if (0..self.length() as i32).contains(&value) {
            self.set_value(value);
        };
    }
}

impl<T: SelectorExt + 'static> Update<(&[&str], i32)> for T {
    fn update(&self, value: (&[&str], i32)) {
        if self.length() != (value.0.len() as u32) {
            self.clear();
            self.add_items(value.0);
        }
        self.update(value.1);
    }
}

/// Trait for file selector widgets.
///
/// Provides methods for creating and configuring file selector widgets.
pub trait FileSelExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_fileselector_add(prt.as_raw()) })
            .with_folder_only(true)
            .with_expandable(false)
            .with_buttons_ok_cancel(false);
        prt.add(&elm);
        elm
    }
    fn set_path(&self, path: &str) {
        let c = path.expect_cstring("FileSelExt::set_path");
        unsafe { elm_fileselector_path_set(self.as_raw(), c.as_ptr()) };
    }
    fn with_path(self, path: &str) -> Self {
        self.set_path(path);
        self
    }
    fn path(&self) -> String {
        unsafe {
            let ptr = elm_fileselector_path_get(self.as_raw());
            match ptr.is_null() {
                true => String::new(),
                false => CStr::from_ptr(ptr).to_string_lossy().into_owned(),
            }
        }
    }
    fn selected(&self) -> String {
        unsafe {
            let ptr = elm_fileselector_selected_get(self.as_raw());
            match ptr.is_null() {
                true => String::new(),
                false => CStr::from_ptr(ptr).to_string_lossy().into_owned(),
            }
        }
    }
    fn set_selected(&self, path: &str) -> bool {
        let c = path.expect_cstring("FileSelExt::set_selected");
        unsafe { elm_fileselector_selected_set(self.as_raw(), c.as_ptr()) != 0 }
    }
    fn with_folder_only(self, value: bool) -> Self {
        unsafe { elm_fileselector_folder_only_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_is_save(self, value: bool) -> Self {
        unsafe { elm_fileselector_is_save_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_multi_select(self, value: bool) -> Self {
        unsafe { elm_fileselector_multi_select_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_hidden_visible(self, value: bool) -> Self {
        unsafe { elm_fileselector_hidden_visible_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_expandable(self, value: bool) -> Self {
        unsafe { elm_fileselector_expandable_set(self.as_raw(), value as Eina_Bool) };
        self
    }
    fn with_buttons_ok_cancel(self, value: bool) -> Self {
        unsafe { elm_fileselector_buttons_ok_cancel_set(self.as_raw(), value as Eina_Bool) };
        self
    }
}

/// Trait for clock widgets.
///
/// Provides methods for creating and configuring clock widgets.
pub trait ClockExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_clock_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn value(&self) -> (i32, i32, i32) {
        let (mut hrs, mut min, mut sec) = (0, 0, 0);
        unsafe { elm_clock_time_get(self.as_raw(), &mut hrs, &mut min, &mut sec) };
        (hrs, min, sec)
    }
    fn set_value(&self, hrs: i32, min: i32, sec: i32) {
        unsafe { elm_clock_time_set(self.as_raw(), hrs, min, sec) };
    }
}

/// Trait for color selector widgets.
///
/// Provides methods for creating and configuring color selector widgets.
pub trait ColorSelExt: InputExt<(i32, i32, i32, i32)> {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_colorselector_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Changed, |wgt| wgt.call_signal(Signal::Selected));
        prt.add(&elm);
        elm
    }
}

/// Trait for background widgets.
pub trait BgExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_bg_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_color(self, r: i32, g: i32, b: i32) -> Self {
        self.set_color(r, g, b);
        self
    }
    fn set_color(&self, r: i32, g: i32, b: i32) {
        if self.is_set() {
            unsafe { elm_bg_color_set(self.as_raw(), r, g, b) };
        }
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("BgExt::set_file");
        unsafe { elm_bg_file_set(self.as_raw(), cfile.as_ptr(), std::ptr::null()) != 0 }
    }
    fn with_option(self, option: BgOption) -> Self {
        if self.is_set() {
            unsafe { elm_bg_option_set(self.as_raw(), Elm_Bg_Option::from(option)) };
        }
        self
    }
}

/// Trait for sliding panel widgets.
pub trait PanelExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_panel_add(prt.as_raw()) })
            .with_orient(PanelOrient::Left)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_orient(self, orient: PanelOrient) -> Self {
        if self.is_set() {
            unsafe { elm_panel_orient_set(self.as_raw(), Elm_Panel_Orient::from(orient)) };
        }
        self
    }
    fn set_hidden(&self, hidden: bool) {
        if self.is_set() {
            unsafe { elm_panel_hidden_set(self.as_raw(), hidden as Eina_Bool) };
        }
    }
    fn hidden(&self) -> bool {
        self.is_set() && unsafe { elm_panel_hidden_get(self.as_raw()) != 0 }
    }
    fn toggle(&self) {
        if self.is_set() {
            unsafe { elm_panel_toggle(self.as_raw()) };
        }
    }
}

/// Trait for notify (toast) widgets.
pub trait NotifyExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_notify_add(prt.as_raw()) })
            .with_timeout(3.0)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_timeout(self, timeout: f64) -> Self {
        self.set_timeout(timeout);
        self
    }
    fn set_timeout(&self, timeout: f64) {
        if self.is_set() {
            unsafe { elm_notify_timeout_set(self.as_raw(), timeout) };
        }
    }
    fn with_align(self, horizontal: Align, vertical: Align) -> Self {
        if self.is_set() {
            unsafe {
                elm_notify_align_set(self.as_raw(), f64::from(horizontal), f64::from(vertical))
            };
        }
        self
    }
}

/// Trait for photo widgets.
pub trait PhotoExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_photo_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("PhotoExt::set_file");
        unsafe { elm_photo_file_set(self.as_raw(), cfile.as_ptr()) != 0 }
    }
    fn with_thumb_size(self, size: i32) -> Self {
        if self.is_set() {
            unsafe { elm_photo_size_set(self.as_raw(), size) };
        }
        self
    }
}

/// Trait for datetime widgets.
pub trait DatetimeExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_datetime_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn value(&self) -> super::Tm {
        let mut tm_ = unsafe { std::mem::zeroed() };
        if self.is_set() {
            unsafe { elm_datetime_value_get(self.as_raw(), &mut tm_) };
        }
        super::Tm::from_tm(tm_)
    }
    fn set_value(&self, value: super::Tm) {
        if !self.is_set() {
            return;
        }
        let tm_ = value.to_tm();
        unsafe { elm_datetime_value_set(self.as_raw(), &tm_) };
    }
}

/// Trait for hoversel (dropdown) widgets.
pub trait HoverselExt: WidgetExt + TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_hoversel_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn add_item(&self, label: &str) -> super::WidgetItem {
        if !self.is_set() {
            return super::WidgetItem::default();
        }
        let c_label = label.expect_cstring("HoverselExt::add_item");
        widget_item_from_efl(unsafe {
            elm_hoversel_item_add(
                self.as_raw(),
                c_label.as_ptr(),
                std::ptr::null(),
                Elm_Icon_Type_ELM_ICON_NONE,
                None,
                std::ptr::null(),
            )
        })
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        eina_list_len(unsafe { elm_hoversel_items_get(self.as_raw()) })
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_hoversel_clear(self.as_raw()) };
        }
    }
    fn with_items(self, items: &[&str]) -> Self {
        for item in items {
            self.add_item(item);
        }
        self
    }
}

/// Trait for diskselector widgets.
pub trait DiskselectorExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_diskselector_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for toolbar widgets.
pub trait ToolbarExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_toolbar_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for genlist widgets (virtualized list, label items).
pub trait GenlistExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_genlist_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for virtual-coordinate grid widgets.
pub trait GridExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_grid_add(prt.as_raw()) })
            .with_grid_size(100, 100)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_grid_size(self, w: i32, h: i32) -> Self {
        if self.is_set() {
            unsafe { elm_grid_size_set(self.as_raw(), w, h) };
        }
        self
    }
    fn pack(&self, child: &impl WidgetExt, x: i32, y: i32, w: i32, h: i32) {
        if !self.is_set() || !child.is_set() {
            return;
        }
        unsafe { elm_grid_pack(self.as_raw(), child.as_raw(), x, y, w, h) };
        child.show();
    }
    fn unpack(&self, child: &impl WidgetExt) {
        if self.is_set() && child.is_set() {
            unsafe { elm_grid_unpack(self.as_raw(), child.as_raw()) };
        }
    }
    fn clear(&self, delete_children: bool) {
        if self.is_set() {
            unsafe { elm_grid_clear(self.as_raw(), delete_children as Eina_Bool) };
        }
    }
}

/// Trait for flip widgets (two faces).
pub trait FlipExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_flip_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn go(&self, mode: FlipMode) {
        if self.is_set() {
            unsafe { elm_flip_go(self.as_raw(), Elm_Flip_Mode::from(mode)) };
        }
    }
}

/// Trait for hover widgets.
pub trait HoverExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_hover_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_target(&self, target: &impl WidgetExt) {
        if self.is_set() && target.is_set() {
            unsafe { elm_hover_target_set(self.as_raw(), target.as_raw()) };
        }
    }
}

/// Trait for context-popup widgets.
pub trait CtxpopupExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        widget_from_efl::<Self>(unsafe { elm_ctxpopup_add(prt.as_raw()) }).with_defaults()
    }
    fn add_item(&self, label: &str) -> super::WidgetItem {
        if !self.is_set() {
            return super::WidgetItem::default();
        }
        let c_label = label.expect_cstring("CtxpopupExt::add_item");
        widget_item_from_efl(unsafe {
            elm_ctxpopup_item_append(
                self.as_raw(),
                c_label.as_ptr(),
                std::ptr::null_mut(),
                None,
                std::ptr::null(),
            )
        })
    }
    fn dismiss(&self) {
        if self.is_set() {
            unsafe { elm_ctxpopup_dismiss(self.as_raw()) };
        }
    }
    fn with_items(self, items: &[&str]) -> Self {
        for item in items {
            self.add_item(item);
        }
        self
    }
}

/// Trait for index (fast-scroll letter) widgets.
pub trait IndexExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_index_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn add_item(&self, letter: &str) -> super::WidgetItem {
        if !self.is_set() {
            return super::WidgetItem::default();
        }
        let c_letter = letter.expect_cstring("IndexExt::add_item");
        widget_item_from_efl(unsafe {
            elm_index_item_append(self.as_raw(), c_letter.as_ptr(), None, std::ptr::null())
        })
    }
    fn go(&self) {
        if self.is_set() {
            unsafe { elm_index_level_go(self.as_raw(), 0) };
        }
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_index_item_clear(self.as_raw()) };
        }
    }
    fn with_items(self, items: &[&str]) -> Self {
        for item in items {
            self.add_item(item);
        }
        self.go();
        self
    }
}

/// Trait for dayselector widgets.
pub trait DayselectorExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_dayselector_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_day(&self, day: Weekday, selected: bool) {
        if self.is_set() {
            unsafe {
                elm_dayselector_day_selected_set(
                    self.as_raw(),
                    Elm_Dayselector_Day::from(day),
                    selected as Eina_Bool,
                )
            };
        }
    }
    fn day_selected(&self, day: Weekday) -> bool {
        self.is_set()
            && unsafe {
                elm_dayselector_day_selected_get(self.as_raw(), Elm_Dayselector_Day::from(day)) != 0
            }
    }
}

/// Trait for actionslider widgets.
pub trait ActionsliderExt: TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_actionslider_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_indicator(self, pos: ActionPos) -> Self {
        if self.is_set() {
            unsafe {
                elm_actionslider_indicator_pos_set(self.as_raw(), Elm_Actionslider_Pos::from(pos))
            };
        }
        self
    }
    fn set_magnet(&self, pos: ActionPos) {
        if self.is_set() {
            unsafe {
                elm_actionslider_magnet_pos_set(self.as_raw(), Elm_Actionslider_Pos::from(pos))
            };
        }
    }
}

/// Trait for bubble widgets.
pub trait BubbleExt: TextExt + ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_bubble_add(prt.as_raw()) })
            .with_pos(BubblePos::TopLeft)
            .with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_pos(self, pos: BubblePos) -> Self {
        if self.is_set() {
            unsafe { elm_bubble_pos_set(self.as_raw(), Elm_Bubble_Pos::from(pos)) };
        }
        self
    }
}

/// Trait for photocam (pannable photo) widgets.
#[cfg(feature = "photocam")]
pub trait PhotocamExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_photocam_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("PhotocamExt::set_file");
        unsafe {
            elm_photocam_file_set(self.as_raw(), cfile.as_ptr())
                == Evas_Load_Error_EVAS_LOAD_ERROR_NONE
        }
    }
    fn with_zoom(self, zoom: f64) -> Self {
        if self.is_set() {
            unsafe { elm_photocam_zoom_set(self.as_raw(), zoom) };
        }
        self
    }
}

/// Trait for gengrid widgets (virtualized grid, label items).
pub trait GengridExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_gengrid_add(prt.as_raw()) })
            .with_defaults()
            .with_signal(Signal::Selected, |wgt| wgt.call_signal(Signal::Changed));
        prt.add(&elm);
        elm
    }
}

/// Trait for slideshow widgets (image-file items).
pub trait SlideshowExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_slideshow_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn add_item(&self, file: &str) -> super::WidgetItem {
        if !self.is_set() {
            return super::WidgetItem::default();
        }
        let data = file.expect_cstring("SlideshowExt::add_item").into_raw();
        widget_item_from_efl(unsafe {
            elm_slideshow_item_add(
                self.as_raw(),
                slideshow_image_class(),
                data as *const c_void,
            )
        })
    }
    fn next(&self) {
        if self.is_set() {
            unsafe { elm_slideshow_next(self.as_raw()) };
        }
    }
    fn previous(&self) {
        if self.is_set() {
            unsafe { elm_slideshow_previous(self.as_raw()) };
        }
    }
    fn with_timeout(self, timeout: f64) -> Self {
        if self.is_set() {
            unsafe { elm_slideshow_timeout_set(self.as_raw(), timeout) };
        }
        self
    }
    fn clear(&self) {
        if self.is_set() {
            unsafe { elm_slideshow_clear(self.as_raw()) };
        }
    }
    fn length(&self) -> u32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_slideshow_count_get(self.as_raw()) }
    }
}

/// Trait for map widgets.
#[cfg(feature = "map")]
pub trait MapExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_map_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_zoom(self, zoom: i32) -> Self {
        if self.is_set() {
            unsafe { elm_map_zoom_set(self.as_raw(), zoom) };
        }
        self
    }
    fn zoom(&self) -> i32 {
        if !self.is_set() {
            return 0;
        }
        unsafe { elm_map_zoom_get(self.as_raw()) }
    }
    fn set_paused(&self, paused: bool) {
        if self.is_set() {
            unsafe { elm_map_paused_set(self.as_raw(), paused as Eina_Bool) };
        }
    }
}

/// Trait for video widgets.
#[cfg(feature = "video")]
pub trait VideoExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_video_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_file(self, file: &str) -> Self {
        self.set_file(file);
        self
    }
    fn set_file(&self, file: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("VideoExt::set_file");
        unsafe { elm_video_file_set(self.as_raw(), cfile.as_ptr()) != 0 }
    }
    fn play(&self) {
        if self.is_set() {
            unsafe { elm_video_play(self.as_raw()) };
        }
    }
    fn pause(&self) {
        if self.is_set() {
            unsafe { elm_video_pause(self.as_raw()) };
        }
    }
    fn stop(&self) {
        if self.is_set() {
            unsafe { elm_video_stop(self.as_raw()) };
        }
    }
}

/// Trait for web widgets.
#[cfg(feature = "web")]
pub trait WebExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_web_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn with_url(self, url: &str) -> Self {
        self.set_url(url);
        self
    }
    fn set_url(&self, url: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let curl = url.expect_cstring("WebExt::set_url");
        unsafe { elm_web_url_set(self.as_raw(), curl.as_ptr()) != 0 }
    }
}

/// Trait for OpenGL view widgets.
pub trait GlviewExt: WidgetExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_glview_add(prt.as_raw()) }).with_defaults();
        if elm.is_set() {
            unsafe {
                elm_glview_mode_set(elm.as_raw(), Elm_GLView_Mode_ELM_GLVIEW_ALPHA);
                elm_object_focus_allow_set(elm.as_raw(), true as Eina_Bool);
                evas_object_focus_set(elm.as_raw(), true as Eina_Bool);
            };
        }
        prt.add(&elm);
        elm
    }
    fn with_gl_size(self, w: i32, h: i32) -> Self {
        if self.is_set() {
            unsafe { elm_glview_size_set(self.as_raw(), w, h) };
        }
        self
    }
    fn gl_size(&self) -> (i32, i32) {
        let mut w = 0;
        let mut h = 0;
        if self.is_set() {
            unsafe { elm_glview_size_get(self.as_raw(), &mut w, &mut h) };
        }
        (w, h)
    }
    fn gl_api(&self) -> Option<GlApi> {
        if !self.is_set() {
            return None;
        }
        // SAFETY: EFL returns its GL API table for this GLView's active context.
        unsafe { GlApi::from_raw(elm_glview_gl_api_get(self.as_raw())) }
    }
    fn changed(&self) {
        if self.is_set() {
            unsafe { elm_glview_changed_set(self.as_raw()) };
        }
    }
    /// `love.load` — GL context is ready.
    fn with_init<F: FnMut() + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).init = Some(Box::new(func));
        }
        self
    }
    /// `love.draw` — called with the Evas GL API and surface size.
    fn with_render<F: FnMut(&GlApi, i32, i32) + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).render = Some(Box::new(func));
        }
        self
    }
    /// `love.keypressed` — EFL keyname (`Up`, `a`, `space`, …).
    fn with_key_down<F: FnMut(&str) + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).key = Some(Box::new(func));
        }
        self
    }
    /// `love.mousepressed` — local x/y and button (1 = left).
    fn with_mouse_down<F: FnMut(i32, i32, i32) + 'static>(self, func: F) -> Self {
        if self.is_set() {
            glview_hooks(self.as_raw()).mouse = Some(Box::new(func));
        }
        self
    }
    /// `love.update(dt)` plus a redraw request each tick.
    fn with_tick<F: FnMut(f64) + 'static>(self, dt: f64, mut func: F) -> Self {
        if self.is_set() {
            let ptr = self.as_raw();
            super::Timer::new(dt, move || {
                func(dt);
                if !ptr.is_null() {
                    unsafe { elm_glview_changed_set(ptr) };
                }
                true
            });
        }
        self
    }
}

const GLVIEW_HOOKS_KEY: &CStr = c"efltk.glview.hooks";

type GlInitCb = Box<dyn FnMut()>;
type GlRenderCb = Box<dyn FnMut(&GlApi, i32, i32)>;
type GlKeyCb = Box<dyn FnMut(&str)>;
type GlMouseCb = Box<dyn FnMut(i32, i32, i32)>;

struct GlviewHooks {
    init: Option<GlInitCb>,
    render: Option<GlRenderCb>,
    key: Option<GlKeyCb>,
    mouse: Option<GlMouseCb>,
    wired: bool,
    pipeline: Option<GlPipeline>,
}

struct GlPipeline {
    program: GLuint,
    vbo: GLuint,
    a_pos: i32,
    a_col: i32,
}

fn glview_hooks(obj: *mut Evas_Object) -> &'static mut GlviewHooks {
    let key = GLVIEW_HOOKS_KEY.as_ptr();
    unsafe {
        let existing = evas_object_data_get(obj, key) as *mut GlviewHooks;
        if !existing.is_null() {
            return &mut *existing;
        }
        let hooks = Box::into_raw(Box::new(GlviewHooks {
            init: None,
            render: None,
            key: None,
            mouse: None,
            wired: false,
            pipeline: None,
        }));
        evas_object_data_set(obj, key, hooks as *const c_void);
        if !(*hooks).wired {
            elm_glview_init_func_set(obj, Some(glview_init_cb));
            elm_glview_render_func_set(obj, Some(glview_render_cb));
            elm_glview_del_func_set(obj, Some(glview_gl_del_cb));
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_KEY_DOWN,
                Some(glview_key_cb),
                std::ptr::null_mut(),
            );
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_MOUSE_DOWN,
                Some(glview_mouse_cb),
                std::ptr::null_mut(),
            );
            evas_object_event_callback_add(
                obj,
                Evas_Callback_Type_EVAS_CALLBACK_DEL,
                Some(glview_hooks_del),
                hooks as *mut c_void,
            );
            (*hooks).wired = true;
        }
        &mut *hooks
    }
}

unsafe extern "C" fn glview_init_cb(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let pipeline = compile_gl_pipeline(unsafe { elm_glview_gl_api_get(obj) });
        let hooks = glview_hooks(obj);
        hooks.pipeline = pipeline;
        let mut init = hooks.init.take();
        if let Some(cb) = init.as_mut() {
            cb();
        }
        glview_hooks(obj).init = init;
    }));
}

unsafe extern "C" fn glview_render_cb(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let raw = elm_glview_gl_api_get(obj);
        if raw.is_null() {
            return;
        }
        let mut w = 0;
        let mut h = 0;
        elm_glview_size_get(obj, &mut w, &mut h);
        if w <= 0 || h <= 0 {
            evas_object_geometry_get(
                obj,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut w,
                &mut h,
            );
        }
        let api = GlApi {
            api: raw,
            obj,
            w,
            h,
            batch: RefCell::new(Vec::new()),
        };
        let mut render = glview_hooks(obj).render.take();
        if let Some(cb) = render.as_mut() {
            cb(&api, w, h);
        }
        glview_hooks(obj).render = render;
        api.flush();
    }));
}

unsafe extern "C" fn glview_gl_del_cb(obj: *mut Evas_Object) {
    if obj.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let Some(pipeline) = glview_hooks(obj).pipeline.take() else {
            return;
        };
        let raw = elm_glview_gl_api_get(obj);
        if raw.is_null() {
            return;
        }
        let api = &*raw;
        if let Some(del) = api.glDeleteProgram {
            del(pipeline.program);
        }
        if let Some(del) = api.glDeleteBuffers {
            del(1, &pipeline.vbo);
        }
    }));
}

unsafe extern "C" fn glview_key_cb(
    _data: *mut c_void,
    _e: *mut Evas,
    obj: *mut Evas_Object,
    event_info: *mut c_void,
) {
    if obj.is_null() || event_info.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let ev = event_info as *mut Evas_Event_Key_Down;
        if (*ev).keyname.is_null() {
            return;
        }
        let name = CStr::from_ptr((*ev).keyname).to_string_lossy();
        let mut key = glview_hooks(obj).key.take();
        if let Some(cb) = key.as_mut() {
            cb(&name);
        }
        glview_hooks(obj).key = key;
    }));
}

unsafe extern "C" fn glview_mouse_cb(
    _data: *mut c_void,
    _e: *mut Evas,
    obj: *mut Evas_Object,
    event_info: *mut c_void,
) {
    if obj.is_null() || event_info.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        let ev = event_info as *mut Evas_Event_Mouse_Down;
        let mut ox = 0;
        let mut oy = 0;
        evas_object_geometry_get(
            obj,
            &mut ox,
            &mut oy,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        let x = (*ev).canvas.x - ox;
        let y = (*ev).canvas.y - oy;
        let button = (*ev).button;
        let mut mouse = glview_hooks(obj).mouse.take();
        if let Some(cb) = mouse.as_mut() {
            cb(x, y, button);
        }
        glview_hooks(obj).mouse = mouse;
    }));
}

unsafe extern "C" fn glview_hooks_del(
    data: *mut c_void,
    _e: *mut Evas,
    _obj: *mut Evas_Object,
    _event_info: *mut c_void,
) {
    if data.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        drop(Box::from_raw(data as *mut GlviewHooks));
    }));
}

/// GLES helpers from `elm_glview_gl_api_get`. Safe to call only inside GL callbacks.
///
/// `fill_rect` batches into one `glDrawArrays` when the GLView shader pipeline
/// compiled; otherwise it falls back to scissored `glClear` per rectangle.
pub struct GlApi {
    api: *mut Evas_GL_API,
    obj: *mut Evas_Object,
    w: i32,
    h: i32,
    batch: RefCell<Vec<f32>>,
}

impl GlApi {
    /// Wraps EFL's GL API table.
    ///
    /// # Safety
    /// `api` must be null or point to a live EFL GL API table for the active
    /// context. The returned value must only be used while that context is
    /// current, such as during the corresponding GLView callback.
    ///
    /// # Safety
    /// `api` must be null or a valid pointer to an Evas_GL_API structure.
    pub unsafe fn from_raw(api: *mut Evas_GL_API) -> Option<Self> {
        if api.is_null() {
            None
        } else {
            Some(Self {
                api,
                obj: std::ptr::null_mut(),
                w: 0,
                h: 0,
                batch: RefCell::new(Vec::new()),
            })
        }
    }
    fn api(&self) -> &Evas_GL_API {
        unsafe { &*self.api }
    }
    pub fn clear_color(&self, r: f32, g: f32, b: f32, a: f32) {
        if let Some(func) = self.api().glClearColor {
            unsafe { func(r, g, b, a) };
        }
    }
    pub fn clear(&self) {
        if let Some(func) = self.api().glClear {
            unsafe { func(GL_COLOR_BUFFER_BIT) };
        }
    }
    pub fn viewport(&self, x: i32, y: i32, w: i32, h: i32) {
        if let Some(func) = self.api().glViewport {
            unsafe { func(x, y, w, h) };
        }
    }
    fn can_batch(&self) -> bool {
        !self.obj.is_null() && self.w > 0 && self.h > 0 && glview_hooks(self.obj).pipeline.is_some()
    }
    /// Fill a top-left-origin rectangle. Batched when a GLES2 pipeline exists.
    pub fn fill_rect(&self, x: i32, y: i32, w: i32, h: i32, view_h: i32, rgb: [f32; 3]) {
        if w <= 0 || h <= 0 {
            return;
        }
        if self.can_batch() {
            let x0 = x as f32;
            let y0 = y as f32;
            let x1 = (x + w) as f32;
            let y1 = (y + h) as f32;
            let mut batch = self.batch.borrow_mut();
            for (px, py) in [(x0, y0), (x1, y0), (x0, y1), (x1, y0), (x1, y1), (x0, y1)] {
                batch.push((px / self.w as f32) * 2.0 - 1.0);
                batch.push(1.0 - (py / self.h as f32) * 2.0);
                batch.extend_from_slice(&rgb);
            }
            return;
        }
        self.fill_rect_scissor(x, y, w, h, view_h, rgb);
    }
    fn fill_rect_scissor(&self, x: i32, y: i32, w: i32, h: i32, view_h: i32, rgb: [f32; 3]) {
        let gy = view_h - y - h;
        let api = self.api();
        if let Some(enable) = api.glEnable {
            unsafe { enable(GL_SCISSOR_TEST) };
        }
        if let Some(scissor) = api.glScissor {
            unsafe { scissor(x, gy, w, h) };
        }
        self.clear_color(rgb[0], rgb[1], rgb[2], 1.0);
        self.clear();
        if let Some(disable) = api.glDisable {
            unsafe { disable(GL_SCISSOR_TEST) };
        }
    }
    fn flush(&self) {
        let verts = self.batch.take();
        if verts.is_empty() || self.obj.is_null() {
            return;
        }
        let Some(pipeline) = glview_hooks(self.obj).pipeline.as_ref() else {
            return;
        };
        let api = self.api();
        let Some(use_program) = api.glUseProgram else {
            return;
        };
        let Some(bind) = api.glBindBuffer else {
            return;
        };
        let Some(buffer_data) = api.glBufferData else {
            return;
        };
        let Some(attrib) = api.glVertexAttribPointer else {
            return;
        };
        let Some(enable_attr) = api.glEnableVertexAttribArray else {
            return;
        };
        let Some(draw) = api.glDrawArrays else {
            return;
        };
        let stride = (5 * std::mem::size_of::<f32>()) as GLsizei;
        let count = (verts.len() / 5) as GLsizei;
        unsafe {
            if let Some(disable) = api.glDisable {
                disable(GL_SCISSOR_TEST);
            }
            use_program(pipeline.program);
            bind(GL_ARRAY_BUFFER, pipeline.vbo);
            buffer_data(
                GL_ARRAY_BUFFER,
                (verts.len() * std::mem::size_of::<f32>()) as GLsizeiptr,
                verts.as_ptr() as *const c_void,
                GL_DYNAMIC_DRAW,
            );
            attrib(
                pipeline.a_pos as GLuint,
                2,
                GL_FLOAT,
                GL_FALSE as GLboolean,
                stride,
                std::ptr::null(),
            );
            enable_attr(pipeline.a_pos as GLuint);
            attrib(
                pipeline.a_col as GLuint,
                3,
                GL_FLOAT,
                GL_FALSE as GLboolean,
                stride,
                (2 * std::mem::size_of::<f32>()) as *const c_void,
            );
            enable_attr(pipeline.a_col as GLuint);
            draw(GL_TRIANGLES, 0, count);
            use_program(0);
            bind(GL_ARRAY_BUFFER, 0);
        }
    }
}

fn compile_shader(api: &Evas_GL_API, kind: GLenum, src: &CStr) -> Option<GLuint> {
    let create = api.glCreateShader?;
    let source = api.glShaderSource?;
    let compile = api.glCompileShader?;
    let getiv = api.glGetShaderiv?;
    let sh = unsafe { create(kind) };
    if sh == 0 {
        return None;
    }
    let ptr = src.as_ptr();
    unsafe {
        source(sh, 1, &ptr, std::ptr::null());
        compile(sh);
        let mut ok = 0;
        getiv(sh, GL_COMPILE_STATUS, &mut ok);
        if ok == 0 {
            if let Some(del) = api.glDeleteShader {
                del(sh);
            }
            return None;
        }
    }
    Some(sh)
}

fn compile_gl_pipeline(raw: *mut Evas_GL_API) -> Option<GlPipeline> {
    if raw.is_null() {
        return None;
    }
    let api = unsafe { &*raw };
    let vs = compile_shader(
        api,
        GL_VERTEX_SHADER,
        c"attribute vec2 a_pos; attribute vec3 a_col; varying vec3 v_col; void main(){ gl_Position = vec4(a_pos, 0.0, 1.0); v_col = a_col; }",
    )?;
    let fs = compile_shader(
        api,
        GL_FRAGMENT_SHADER,
        c"precision mediump float; varying vec3 v_col; void main(){ gl_FragColor = vec4(v_col, 1.0); }",
    )?;
    let create_prog = api.glCreateProgram?;
    let attach = api.glAttachShader?;
    let bind_attr = api.glBindAttribLocation?;
    let link = api.glLinkProgram?;
    let getiv = api.glGetProgramiv?;
    let gen_buffers = api.glGenBuffers?;
    let prog = unsafe { create_prog() };
    if prog == 0 {
        return None;
    }
    unsafe {
        attach(prog, vs);
        attach(prog, fs);
        bind_attr(prog, 0, c"a_pos".as_ptr());
        bind_attr(prog, 1, c"a_col".as_ptr());
        link(prog);
        let mut ok = 0;
        getiv(prog, GL_LINK_STATUS, &mut ok);
        if let Some(del) = api.glDeleteShader {
            del(vs);
            del(fs);
        }
        if ok == 0 {
            if let Some(del) = api.glDeleteProgram {
                del(prog);
            }
            return None;
        }
        let mut vbo = 0;
        gen_buffers(1, &mut vbo);
        if vbo == 0 {
            if let Some(del) = api.glDeleteProgram {
                del(prog);
            }
            return None;
        }
        Some(GlPipeline {
            program: prog,
            vbo,
            a_pos: 0,
            a_col: 1,
        })
    }
}

/// Trait for conformant widgets (keyboard/indicator-aware container).
pub trait ConformantExt: ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_conformant_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
}

/// Trait for layout (Edje) widgets.
pub trait LayoutExt: TextExt + ContainerExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_layout_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn set_file(&self, file: &str, group: &str) -> bool {
        if !self.is_set() {
            return false;
        }
        let cfile = file.expect_cstring("LayoutExt::set_file");
        let cgroup = group.expect_cstring("LayoutExt::set_file group");
        let group_ptr = if group.is_empty() {
            std::ptr::null()
        } else {
            cgroup.as_ptr()
        };
        unsafe { elm_layout_file_set(self.as_raw(), cfile.as_ptr(), group_ptr) != 0 }
    }
}

/// Trait for multibuttonentry widgets.
pub trait MultibuttonentryExt: SelectorExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm = widget_from_efl::<Self>(unsafe { elm_multibuttonentry_add(prt.as_raw()) })
            .with_defaults();
        prt.add(&elm);
        elm
    }
}

/// Trait for combobox widgets.
pub trait ComboboxExt: SelectorExt + TextExt {
    fn new(prt: &impl ContainerExt) -> Self {
        let elm =
            widget_from_efl::<Self>(unsafe { elm_combobox_add(prt.as_raw()) }).with_defaults();
        prt.add(&elm);
        elm
    }
    fn hover_begin(&self) {
        if self.is_set() {
            unsafe { elm_combobox_hover_begin(self.as_raw()) };
        }
    }
    fn hover_end(&self) {
        if self.is_set() {
            unsafe { elm_combobox_hover_end(self.as_raw()) };
        }
    }
    fn expanded(&self) -> bool {
        self.is_set() && unsafe { elm_combobox_expanded_get(self.as_raw()) != 0 }
    }
}

/// LÖVE-shaped game callbacks. The EFL host below is `love.run`.
pub trait Game: Default + 'static {
    fn load(&mut self) {}
    fn update(&mut self, dt: f64);
    fn draw(&self, gl: &GlApi, w: i32, h: i32);
    fn keypressed(&mut self, key: &str);
    fn mount(prt: &impl ContainerExt) -> super::Timer {
        let world = Rc::new(RefCell::new(Self::default()));
        world.borrow_mut().load();
        let view = super::Glview::new(prt)
            .with_weight(true, true)
            .with_key_down({
                let world = world.clone();
                move |key| world.borrow_mut().keypressed(key)
            })
            .with_render({
                let world = world.clone();
                move |gl, w, h| {
                    world.borrow_mut().update(0.25);
                    world.borrow().draw(gl, w, h);
                }
            });
        super::Timer::new(0.25, move || {
            unsafe { elm_glview_changed_set(view.as_raw()) };
            true
        })
    }
    fn run(title: &str, width: i32, height: i32) -> EflResult<()> {
        run_with_guard(|| {
            let win = super::Window::new("Main", title)
                .with_min_size(width, height)
                .with_center(true);
            let timer = Self::mount(&win);
            (win, timer)
        })
    }
}

/// Trait for component-based UI patterns.
///
/// Provides a component architecture for building reactive UIs with
/// separate state, events, and view definitions.
///
/// Components follow the Elm architecture pattern with:
/// - `Event`: Messages that trigger state changes
/// - `State`: The application state
/// - `handle`: Function to process events and update state
/// - `update`: Function to update the view based on state
/// - `view`: Function to build the UI
///
/// Keep the [`ComponentMount`] returned by [`Component::mount`] alive while the
/// component should continue processing events. Drop it before deleting its
/// parent widget; [`Component::run`] handles this before EFL shuts down.
pub trait Component: Sized + 'static {
    type Event: 'static;
    type State: Default + 'static;
    fn new(parent: &impl ContainerExt, sender: Sender<Self::Event>) -> Self;
    fn handle(msg: Self::Event, model: &mut Self::State, sender: Sender<Self::Event>) -> bool;
    fn update(&self, model: &Self::State);
    fn mount(prt: &impl ContainerExt) -> super::Timer {
        let (sender, receiver) = channel::<Self::Event>();
        let mut model = Self::State::default();
        let view = Self::new(prt, sender.clone());
        view.update(&model);
        super::Timer::new(0.16, move || {
            let mut update = false;
            while let Ok(msg) = receiver.try_recv() {
                update = Self::handle(msg, &mut model, sender.clone()) || update;
            }
            if update {
                view.update(&model);
            }
            true
        })
    }
    fn run(title: &str, width: i32, height: i32) -> EflResult<()> {
        run_with_guard(move || {
            let win = super::Window::new("Main", title)
                .with_min_size(width, height)
                .with_center(true);
            let timer = Self::mount(&win);
            (win, timer)
        })
    }
}

#[cfg(test)]
mod callback_tests {
    use super::{box_callback, drop_boxed_callback, ecore_task_cb};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    struct DropCount(Arc<AtomicUsize>);

    impl Drop for DropCount {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn callback_data<F: FnMut() -> bool + 'static>(func: F) -> *mut std::ffi::c_void {
        let callback: Box<dyn FnMut() -> bool> = Box::new(func);
        Box::into_raw(Box::new(callback)).cast()
    }

    #[test]
    fn timer_callback_frees_closure_when_it_returns_false() {
        let dropped = Arc::new(AtomicUsize::new(0));
        let token = DropCount(Arc::clone(&dropped));
        let data = callback_data(move || {
            let _ = &token;
            false
        });

        // SAFETY: data is the exact boxed callback representation expected by the trampoline.
        let keep = unsafe { ecore_task_cb(data) };
        assert_eq!(keep, 0);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn timer_callback_retains_then_frees_closure() {
        let dropped = Arc::new(AtomicUsize::new(0));
        let token = DropCount(Arc::clone(&dropped));
        let calls = Arc::new(AtomicUsize::new(0));
        let callback_calls = Arc::clone(&calls);
        let data = callback_data(move || {
            let _ = &token;
            callback_calls.fetch_add(1, Ordering::SeqCst) == 0
        });

        // SAFETY: data is kept alive across the first call and freed by the second.
        assert_eq!(unsafe { ecore_task_cb(data) }, 1);
        assert_eq!(dropped.load(Ordering::SeqCst), 0);
        assert_eq!(unsafe { ecore_task_cb(data) }, 0);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn timer_callback_contains_panics_and_frees_closure() {
        let dropped = Arc::new(AtomicUsize::new(0));
        let token = DropCount(Arc::clone(&dropped));
        let data = callback_data(move || {
            let _ = &token;
            panic!("timer callback panic");
        });

        // SAFETY: data is the exact boxed callback representation expected by the trampoline.
        let keep = unsafe { ecore_task_cb(data) };
        assert_eq!(keep, 0);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn widget_callback_data_is_freed_once() {
        let dropped = Arc::new(AtomicUsize::new(0));
        let token = DropCount(Arc::clone(&dropped));
        let data = box_callback::<crate::Button, _>(move |_| {
            let _ = &token;
        });

        // SAFETY: data was allocated by box_callback for this widget type.
        unsafe { drop_boxed_callback::<crate::Button>(data.cast()) };
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }
}
