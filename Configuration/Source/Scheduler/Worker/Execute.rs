//! # Scheduler::Worker::Execute: run one task, isolate panics
//!
//! ## Contract
//!
//! - `Fn(Identifier, Task)`: executes one task inside `Guarded::WorkerGuarded`,
//!   catching a panic so the worker stays alive.
//!
//! ## Limits
//!
//! - Logs a panic payload; it never propagates it.

impl super::SchedulerWorker {

	/// Executes one task, catching a panic so the worker stays alive.
	pub(super) async fn Execute(Identifier:usize, Task:Task::EchoTaskRow) {
		trace!(
			"[Worker {}] Executing task with priority: {:?}.",

			Identifier, Task.Priority
		);

		if let Err(Panic) = crate::Scheduler::RunInside::Fn(Guarded {
			Operation:Task.Operation,
		})
		.await
		{
			warn!(
				"[Worker {}] Task panicked; worker continues: {}.",

				Identifier,

				Panic
					.downcast_ref::<&str>()
					.map(|Text| (*Text).to_string())
					.or_else(|| Panic.downcast_ref::<String>().cloned())
					.unwrap_or_else(|| "non-string panic payload".to_string())
			);
		}
	}
}

use log::{trace, warn};

use crate::Task;

use super::Guarded::WorkerGuarded as Guarded;
