//! # Scheduler::Worker::StealLevel: steal for one priority level
//!
//! ## Contract
//!
//! - `Fn(&self, Injector, Stealers, Local) -> Option<Task::EchoTaskRow>`:
//!   steals one task for one priority level through the worker's context.
//!
//! ## Limits
//!
//! - Delegates to `Context::StealingQueueContextRow::Steal`.

impl super::SchedulerWorker {
	/// Steals one task for one priority level.
	pub(super) fn StealLevel(
		&self,

		Injector: &crossbeam_deque::Injector<Task::EchoTaskRow>,

		Stealers: &[crossbeam_deque::Stealer<Task::EchoTaskRow>],

		Local: &crossbeam_deque::Worker<Task::EchoTaskRow>,
	) -> Option<Task::EchoTaskRow> {
		self.Context.Steal(Injector, Stealers, Local)
	}
}

use crate::Task;
