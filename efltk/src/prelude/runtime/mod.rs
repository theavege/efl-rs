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
