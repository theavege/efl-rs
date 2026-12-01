use super::*;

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
/// Keep the [`Timer`] returned by [`Component::mount`] alive while the
/// component should continue processing events. Drop it before deleting its
/// parent widget; [`Component::run`] handles this before EFL shuts down.
pub trait Component: Sized + 'static {
    type Event: 'static;
    type State: Default + 'static;
    fn new(parent: &impl ContainerExt, sender: Sender<Self::Event>) -> Self;
    fn handle(msg: Self::Event, model: &mut Self::State, sender: Sender<Self::Event>) -> bool;
    fn update(&self, model: &Self::State);
    fn mount(prt: &impl ContainerExt) -> crate::Timer {
        let (sender, receiver) = channel::<Self::Event>();
        let mut model = Self::State::default();
        let view = Self::new(prt, sender.clone());
        view.update(&model);
        crate::Timer::new(0.16, move || {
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
            let win = crate::Window::new("Main", title)
                .with_min_size(width, height)
                .with_center(true);
            let timer = Self::mount(&win);
            (win, timer)
        })
    }
}

#[cfg(test)]
mod callback_tests {
    use super::runtime::{EcoreTimerCallback, box_callback, drop_boxed_callback, ecore_task_cb};
    use crate::TimerState;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use std::{ptr::NonNull, rc::Rc};

    struct DropCount(Arc<AtomicUsize>);

    impl Drop for DropCount {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn callback_data<F: FnMut() -> bool + 'static>(
        func: F,
    ) -> (*mut std::ffi::c_void, Rc<TimerState>) {
        let state = Rc::new(TimerState::default());
        state
            .timer
            .set(NonNull::new(1usize as *mut efltk_sys::Ecore_Timer));
        let callback = Box::new(EcoreTimerCallback {
            func: Box::new(func),
            state: Rc::clone(&state),
        });
        (Box::into_raw(callback).cast(), state)
    }

    #[test]
    fn timer_callback_frees_closure_when_it_returns_false() {
        let dropped = Arc::new(AtomicUsize::new(0));
        let token = DropCount(Arc::clone(&dropped));
        let (data, _state) = callback_data(move || {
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
        let (data, _state) = callback_data(move || {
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
        let (data, _state) = callback_data(move || {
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
