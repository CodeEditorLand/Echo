//! # Scheduler::InWorker: is this an Echo worker task?
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when the current task is executing on an Echo
//!   worker.
//!
//! ## Limits
//!
//! - Reads the task-local marker only.

/// True when the current task is executing on an Echo worker.
pub fn Fn() -> bool { super::InsideWorker.try_with(|_| ()).is_ok() }
