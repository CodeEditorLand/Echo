//! # Scheduler::Methods::SubmitTo: submit one task to a named queue
//!
//! ## Contract
//!
//! - `Fn<F>(&self, Name, Operation, Priority)`: like `Submit`, but gates the
//!   task on the named queue's semaphore when that queue carries a `Limit`; an
//!   unknown name or `Unlimited` submits ungated.
//!
//! ## Limits
//!
//! - A task waiting for a free permit occupies its worker until one is
//!   released.

impl super::super::EchoScheduler {
	/// Submits one task to a named queue, honouring that queue's limit.
	///
	/// A queue configured with `Concurrency::SchedulerConcurrency::Limit` wraps
	/// `Operation` so the task holds one semaphore permit for its whole run; a
	/// queue that is unknown or configured as `Unlimited` submits without
	/// gating.
	///
	/// ## Parameters
	///
	/// * `Name` - The named queue this task belongs to.
	/// * `Operation` - The future to execute.
	/// * `Priority` - The priority for this task.
	pub fn SubmitTo<F>(
		&self,

		Name: &str,

		Operation: F,

		Priority: Task::Priority::TaskPriorityEnum,
	) where
		F: Future<Output = ()> + Send + 'static, {
		let Some(Limit) = self.QueueLimits.get(Name).cloned() else {
			self.Submit(Operation, Priority);

			return;
		};

		let QueueName = Name.to_string();

		self.Queue.Submit(Task::EchoTaskRow::Create(
			async move {
				match Limit.acquire_owned().await {
					Ok(_Permit) => {
						Operation.await;
					},

					Err(Closed) => {
						warn!(
							"[Scheduler] Named queue '{}' semaphore is \
							 closed; dropping task.",
							QueueName
						);
					},
				}
			},
			Priority,
		));
	}
}

use std::future::Future;

use log::warn;

use crate::Task;
