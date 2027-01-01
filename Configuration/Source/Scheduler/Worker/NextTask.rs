//! # Scheduler::Worker::NextTask: highest-priority task first
//!
//! ## Contract
//!
//! - `Fn(&self) -> Option<Task::EchoTaskRow>`: returns the next task, highest
//!   priority level first, local deque before stealing at each level.
//!
//! ## Limits
//!
//! - The steal order is fixed: `High`, then `Normal`, then `Low`.

impl super::SchedulerWorker {

	/// Returns the next task, highest priority level first.
	///
	/// Within each level the local deque is checked before stealing, so a
	/// worker holding a lower-priority local batch cannot delay a higher
	/// priority task sitting in an injector or a peer deque.
	pub(super) fn NextTask(&self) -> Option<Task::EchoTaskRow> {
		self.Context
			.Local
			.0
			.pop()
			.or_else(|| {
				self.StealLevel(
					&self.Context.Share.Injector.0,

					&self.Context.Share.Stealer.0,

					&self.Context.Local.0,
				)
			})
			.or_else(|| self.Context.Local.1.pop())
			.or_else(|| {
				self.StealLevel(
					&self.Context.Share.Injector.1,

					&self.Context.Share.Stealer.1,

					&self.Context.Local.1,
				)
			})
			.or_else(|| self.Context.Local.2.pop())
			.or_else(|| {
				self.StealLevel(
					&self.Context.Share.Injector.2,

					&self.Context.Share.Stealer.2,

					&self.Context.Local.2,
				)
			})
	}
}

use crate::Task;
