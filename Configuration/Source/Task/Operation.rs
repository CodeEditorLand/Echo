//! # Task::Operation: the future a worker awaits
//!
//! ## Contract
//!
//! - `Type = Pin<Box<dyn Future<Output = ()> + Send>>`: the one shape every
//!   task stores.
//! - `MUST NOT` yield a value or borrow its caller (mechanism: `Future<Output =
//!   ()>` plus the `'static` trait-object default).
//!
//! ## Limits
//!
//! - The alias enforces no pinning policy beyond `Pin<Box<..>>`; the future is
//!   pinned at the submission site.

/// A boxed, pinned, send-safe asynchronous operation.
pub type TaskOperationType = Pin<Box<dyn Future<Output = ()> + Send>>;

use std::{future::Future, pin::Pin};
