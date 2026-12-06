//! # Task::Operation: the future a worker awaits
//!
//! ## What this is
//!
//! The one alias every task stores: a future that yields nothing, is safe to
//! send between threads and owns everything it captures.
//!
//! ## Why it exists
//!
//! A worker must hold a task it did not create, so the future must be boxed
//! and pinned at the submission site. Spelling the alias once means every
//! task carries the same shape and no worker sees a second one.
//!
//! ## What it refuses
//!
//! - An output: a task is run for its effect; it reports nothing.
//! - A borrow: `'static` is required, so a task outlives no caller.
//! - A local future: `Send` is required, so it can cross workers.
//!
//! Exports: `Type`, the boxed operation.

use std::{future::Future, pin::Pin};

/// A boxed, pinned, send-safe asynchronous operation.
pub type Type = Pin<Box<dyn Future<Output = ()> + Send>>;
