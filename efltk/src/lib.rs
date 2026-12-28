#![doc = include_str!("../README.md")]

pub mod error;
pub mod prelude;
mod runtime;
#[cfg(test)]
mod tests;
mod widgets;

pub use error::{CStringExt, EflError, EflResult};
pub(crate) use runtime::TimerState;
pub use runtime::{ElmObjectItem, Timer, WidgetItem};
pub use widgets::*;
