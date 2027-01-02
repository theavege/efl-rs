use super::*;

fn drive<E, S>(
    parent: *mut Evas_Object,
    receiver: &std::sync::mpsc::Receiver<E>,
    model: &mut S,
    sender: &Sender<E>,
    mut handle: impl FnMut(E, &mut S, Sender<E>) -> bool,
    mut update: impl FnMut(&S),
) -> bool {
    if !super::runtime::widget_is_live(parent) {
        return false;
    }
    let mut refresh = false;
    while let Ok(msg) = receiver.try_recv() {
        if !super::runtime::widget_is_live(parent) {
            return false;
        }
        refresh = handle(msg, model, sender.clone()) || refresh;
    }
    if refresh && super::runtime::widget_is_live(parent) {
        update(model);
    }
    super::runtime::widget_is_live(parent)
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
/// Keep the [`Timer`] returned by [`Component::mount`] alive while the
/// component should continue processing events. The timer also stops on its
/// own when the parent widget is no longer live, so deleting that parent does
/// not leave polling running against child handles. [`Component::run`] owns
/// its timer through shutdown.
///
/// [`Component::handle`] returns `true` when `update` should run. A failed
/// timer allocation leaves `mount` with an empty timer (`is_set()` is
/// `false`); the view has already been built.
pub trait Component: Sized + 'static {
    type Event: 'static;
    type State: Default + 'static;
    fn new(parent: &impl ContainerExt, sender: Sender<Self::Event>) -> Self;
    /// Reduce one event into `model`.
    ///
    /// Return `true` when [`Component::update`] should refresh the widgets.
    /// Returns are combined with logical or across the events drained in one
    /// timer tick, so one `true` is enough to update.
    fn handle(msg: Self::Event, model: &mut Self::State, sender: Sender<Self::Event>) -> bool;
    fn update(&self, model: &Self::State);
    fn mount(prt: &impl ContainerExt) -> crate::Timer {
        if !prt.is_set() {
            return crate::Timer::default();
        }
        let parent = prt.as_raw();
        let (sender, receiver) = channel::<Self::Event>();
        let mut model = Self::State::default();
        let view = Self::new(prt, sender.clone());
        view.update(&model);
        crate::Timer::new(0.16, move || {
            drive(
                parent,
                &receiver,
                &mut model,
                &sender,
                Self::handle,
                |state| view.update(state),
            )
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
mod poll_tests {
    use super::*;

    #[test]
    fn dead_parent_does_not_drain_events_or_update() {
        let (sender, receiver) = channel::<u8>();
        sender.send(7).unwrap();
        let mut model = 0u8;
        let mut updates = 0;
        let keep = drive(
            1usize as *mut Evas_Object,
            &receiver,
            &mut model,
            &sender,
            |msg, model, _| {
                *model = msg;
                true
            },
            |_| updates += 1,
        );
        assert!(!keep);
        assert_eq!(model, 0);
        assert_eq!(updates, 0);
        assert_eq!(receiver.try_recv(), Ok(7));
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
