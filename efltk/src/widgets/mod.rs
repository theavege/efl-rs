use crate::{WidgetItem, prelude::*};
use efltk_sys::*;
use std::{ffi::c_void, marker::PhantomData, ptr::NonNull};

macro_rules! impl_widget {
    ($name:ident) => {
        /// EFL object wrapper. The handle is the pointer; liveness is a thread-local set.
        ///
        /// Not `Send`/`Sync`: the widget lives on the EFL main thread.
        pub struct $name(Option<NonNull<Evas_Object>>, PhantomData<*const ()>);

        impl Default for $name {
            fn default() -> Self {
                Self(None, PhantomData)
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
                track_widget(obj);
                Self(NonNull::new(obj), PhantomData)
            }

            fn is_set(&self) -> bool {
                self.0
                    .map(|ptr| widget_is_live(ptr.as_ptr()))
                    .unwrap_or(false)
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
