use efltk_sys::{Ecore_Timer, Evas_Object};
use std::{cell::Cell, marker::PhantomData, ptr::NonNull, rc::Rc};

pub(crate) struct TimerState {
    pub(crate) timer: Cell<Option<NonNull<Ecore_Timer>>>,
    pub(crate) running: Cell<bool>,
    pub(crate) cancelled: Cell<bool>,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            timer: Cell::new(None),
            running: Cell::new(false),
            cancelled: Cell::new(false),
        }
    }
}

pub struct Timer {
    pub(crate) state: Rc<TimerState>,
    pub(crate) owns_callback: bool,
    pub(crate) _not_send: PhantomData<*const ()>,
}

impl Timer {
    /// Takes ownership of a raw EFL timer handle.
    ///
    /// # Safety
    /// `obj` must be null or a live timer pointer returned by EFL on the current
    /// EFL main thread. It must not be used by another owner while wrapped.
    pub unsafe fn from_raw(obj: *mut Ecore_Timer) -> Self {
        Self {
            state: Rc::new(TimerState {
                timer: Cell::new(NonNull::new(obj)),
                ..TimerState::default()
            }),
            owns_callback: false,
            _not_send: PhantomData,
        }
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            state: Rc::new(TimerState::default()),
            owns_callback: false,
            _not_send: PhantomData,
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.del();
    }
}

/// Opaque Elementary item. Not an [`Evas_Object`].
///
/// The generated bindings often collapse `Elm_Object_Item` and `Evas_Object`
/// because both are typedefs of `Eo`. Handles keep them distinct so an item
/// pointer cannot be passed where an object is required.
#[repr(C)]
pub struct ElmObjectItem {
    _private: [u8; 0],
}

/// Non-owning handle to an Elementary item.
///
/// The handle is the pointer. Liveness lives in a thread-local set, so every
/// alias observes `del()` and parent deletion.
#[derive(Clone, Copy, Default)]
pub struct WidgetItem(
    pub(crate) Option<NonNull<ElmObjectItem>>,
    pub(crate) PhantomData<*const ()>,
);
