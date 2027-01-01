//! # Task::Create: box a future into a task
//!
//! ## Contract
//!
//! - `Fn<F>(Operation, Priority) -> Struct`: boxes and pins the future.
//!
//! ## Limits
//!
//! - Accepts only a `Send + 'static` future with `Output = ()`.

impl EchoTaskRow {
	/// Creates a task from a future and a priority.
	///
	/// ## Parameters
	///
	/// * `Operation` - The future to execute.
	/// * `Priority` - The priority for this task.
	pub fn Create<F>(
		Operation: F,

		Priority: Priority::TaskPriorityEnum,
	) -> Self
	where
		F: Future<Output = ()> + Send + 'static, {
		Self { Operation: Box::pin(Operation), Priority }
	}
}

use std::future::Future;

use super::{EchoTaskRow, Priority};
