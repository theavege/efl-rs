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
//! - Deleting a widget or its parent invalidates every wrapper handle to that object
//!
//! ## Parent-Child Relationships
//!
//! - Widgets do **not** borrow their parent's lifetime
//! - Parent widgets own their children in the EFL object tree
//! - Deleting a parent widget automatically deletes all its children
//! - Child widgets can outlive their parent in Rust; `is_set()` then returns `false`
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
        collections::HashMap,
        ffi::{CStr, CString, c_char, c_void},
        marker::PhantomData,
        panic::{AssertUnwindSafe, catch_unwind},
        ptr::NonNull,
        rc::{Rc, Weak},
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
