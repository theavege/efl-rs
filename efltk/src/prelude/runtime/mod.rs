use super::*;

mod callbacks;
mod lifecycle;
mod liveness;
mod timers;

pub use callbacks::{set_callback_panic_hook, spawn_main};
pub use lifecycle::{exit, run, run_with_guard};

pub(crate) use callbacks::{
    attach_item_del_cb, box_callback, catch_callback_unwind, eina_list_len, gengrid_label_class,
    genlist_label_class, install_widget_callback, slideshow_image_class, smart_cb,
};
pub(crate) use liveness::{
    delete_widget, note_item_deleted, track_widget, widget_is_live, widget_item_from_efl,
};

#[cfg(test)]
pub(crate) use callbacks::drop_boxed_callback;
#[cfg(test)]
pub(crate) use timers::{EcoreTimerCallback, ecore_task_cb};

/// EFL's init, shutdown, and main loop are process-global and not thread-safe.
/// Lib tests run in parallel, so every section that enters EFL shares this lock.
/// Re-entrant on the thread that already holds it: `run_with_guard` locks, and a
/// test may lock around that call plus a follow-up init.
pub(crate) struct EflLock {
    guard: Option<std::sync::MutexGuard<'static, ()>>,
}

thread_local! {
    static EFL_LOCK_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

static EFL_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) fn lock_efl() -> EflLock {
    EFL_LOCK_DEPTH.with(|depth| {
        let current = depth.get();
        depth.set(current + 1);
        let guard = if current == 0 {
            Some(
                EFL_LOCK
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            )
        } else {
            None
        };
        EflLock { guard }
    })
}

impl Drop for EflLock {
    fn drop(&mut self) {
        EFL_LOCK_DEPTH.with(|depth| {
            depth.set(depth.get().saturating_sub(1));
        });
        drop(self.guard.take());
    }
}
