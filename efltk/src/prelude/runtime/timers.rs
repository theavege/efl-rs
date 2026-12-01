use super::*;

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
