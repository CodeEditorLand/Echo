//! # Scheduler::Worker::Guarded: panic-isolating task future
//!
//! ## Contract
//!
//! - `Struct`: a task future whose polls are guarded so a panic cannot kill the
//!   worker.
//! - `ImplFuture`: `Output = Result<(), Box<dyn Any + Send>>`; catches a panic
//!   at the poll boundary.
//!
//! ## Limits
//!
//! - Wraps one operation only.

use crate::Task;

/// A task future whose polls are guarded so a panic cannot kill the worker.
pub struct Struct {
	/// The future being polled.
	pub(super) Operation:Task::Operation::Type,
}

pub mod ImplFuture;
