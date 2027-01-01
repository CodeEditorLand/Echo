//! # Scheduler::Worker::Run: the worker loop
//!
//! ## Contract
//!
//! - `Fn(self)`: runs tasks until the pool's flag says stop and the queue is
//!   drained; visits levels in `High`, `Normal`, `Low` order; waits up to 5 ms
//!   on `Share.Wake` when idle.
//!
//! ## Limits
//!
//! - A task that never yields blocks its worker.

impl super::SchedulerWorker {

	/// Runs tasks until the pool's flag says stop and the queue is drained.
	///
	/// Visits each level in `High`, `Normal`, `Low` order and, within a level,
	/// tries the local deque before stealing from the injector and peers. A
	/// panicking task is logged and does not terminate the worker. When the
	/// flag is false and no task is left anywhere, exits. While running and
	/// idle, waits up to 5 ms on `Share.Wake` before checking again.
	pub async fn Run(self) {
		trace!("[Worker {}] Starting run loop.", self.Context.Identifier);

		loop {
			let Running = self.IsRunning.load(Ordering::Relaxed);

			match self.NextTask() {
				Some(Task) => {
					Self::Execute(self.Context.Identifier, Task).await;
				},

				None => {
					// Nothing left anywhere: stop once asked, else wait for a
					// submission or re-poll after 5 ms if the notification
					// was missed.
					if !Running {
						break;
					}

					let _ = timeout(
						Duration::from_millis(5),

						self.Context.Share.Wake.notified(),
					)
					.await;
				},
			}
		}

		trace!("[Worker {}] Run loop finished.", self.Context.Identifier);
	}
}

use std::sync::atomic::Ordering;

use log::trace;

use tokio::time::{Duration, timeout};
