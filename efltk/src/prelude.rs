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
//! - The stored address is not liveness. A thread-local set records live objects and items
//! - Widgets are `!Send` and `!Sync` - they are confined to the EFL main loop thread
//! - The EFL library owns the actual memory; Rust wrappers are thin handles
//! - `del()` removes the pointer from that set before the native delete, so every alias is empty
//! - Deleting a parent removes child pointers when EFL deletes those children
//!
//! ## Parent-Child Relationships
//!
//! - Widgets do **not** borrow their parent's lifetime
//! - Parent widgets own their children in the EFL object tree
//! - Deleting a parent widget automatically deletes all its children
//! - Child handles can outlive the parent value; `is_set()` is then `false`
//! - A pointer missing from the live set is an empty handle. Safe methods must not pass it to EFL
//! - Macro-generated handles are pure pointers. Extra state belongs in native object data, so every alias sees it
//! - `WidgetItem` is an `ElmObjectItem` pointer, not an `Evas_Object`
//!
//! ## Threading Model
//!
//! - **All EFL objects live on the main loop thread**
//! - Widget wrappers are `!Send`/`!Sync` to enforce this at compile time
//! - Use `spawn_main` to marshal `Send + 'static` work from another thread
//! - `spawn_main` uses Ecore's thread-safe main-loop dispatch mechanism
//! - Use `Timer` for work scheduled by the EFL event loop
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
        cell::{Cell, RefCell},
        ffi::{CStr, CString, c_char, c_void},
        marker::PhantomData,
        panic::{AssertUnwindSafe, catch_unwind},
        ptr::NonNull,
        rc::Rc,
        sync::{Mutex, OnceLock, mpsc::channel},
    },
};

mod component;
mod containers;
mod core;
#[cfg(feature = "game")]
mod game;
mod runtime;
mod selectors;
mod widgets;

pub use component::*;
pub use containers::*;
pub use core::*;
#[cfg(feature = "game")]
pub use game::*;
pub use runtime::*;
pub use selectors::*;
pub use widgets::*;
