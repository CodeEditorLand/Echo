//! # Scheduler::Methods::Submit: submit one task to the pool
//!
//! ## Contract
//!
//! - `Fn<F>(&self, Operation, Priority)`: wraps the future in
//!   `Task::EchoTaskRow` and submits it to the pool's queue.
//!
//! ## Limits
//!
//! - Does not gate on named-queue limits; `SubmitTo::Fn` does.

impl super::super::EchoScheduler {
	/// Submits one task to the pool's queue.
	///
	/// The next free worker takes it according to its priority and the steal
	/// order.
	///
	/// ## Parameters
	///
	/// * `Operation` - The future to execute.
	/// * `Priority` - The priority for this task.
	pub fn Submit<F>(
		&self,

		Operation: F,

		Priority: Task::Priority::TaskPriorityEnum,
	) where
		F: Future<Output = ()> + Send + 'static, {
		self.Queue.Submit(Task::EchoTaskRow::Create(Operation, Priority));
	}
}

use std::future::Future;

use crate::Task;
