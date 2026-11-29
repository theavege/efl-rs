use crate::{WidgetItem, prelude, prelude::*};
use efltk_sys::*;
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    marker::PhantomData,
    ptr::NonNull,
    rc::Rc,
};

macro_rules! impl_widget {
    ($name:ident) => {
        /// EFL object wrapper. Not `Send`/`Sync`: the widget lives on the EFL main thread.
        pub struct $name(Option<std::ptr::NonNull<Evas_Object>>, Rc<Cell<bool>>);

        impl Default for $name {
            fn default() -> Self {
                Self(None, Rc::new(Cell::new(false)))
            }
        }

        unsafe impl WidgetExt for $name {
            fn as_raw(&self) -> *mut Evas_Object {
                assert!(self.is_set(), concat!("Empty ", stringify!($name), "!"));
                self.0
                    .expect(concat!("Empty ", stringify!($name), "!"))
                    .as_ptr()
            }

            unsafe fn from_raw(obj: *mut Evas_Object) -> Self {
                let alive = crate::prelude::widget_liveness(obj)
                    .unwrap_or_else(|| Rc::new(Cell::new(false)));
                Self(std::ptr::NonNull::new(obj), alive)
            }

            fn is_set(&self) -> bool {
                self.0.is_some() && self.1.get()
            }
        }
    };
}

mod basic;
mod containers;
mod selectors;

pub use basic::*;
pub use containers::*;
pub use selectors::*;
